//! Shared cumulative byte/operation budgets and in-process read view identities.
//! No claim of atomic source acquisition, filesystem snapshot selection, or
//! persistent cache identity. All consumers of a session must share its budget.

use crate::{BlockDevice, Result, StorageError, validate_device};
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct ReadBudget {
    remaining: Arc<Mutex<(u64, u64)>>,
}

impl ReadBudget {
    pub fn new(bytes: u64, operations: u64) -> Result<Self> {
        if bytes == 0 || operations == 0 {
            return Err(StorageError::ResourceLimit);
        }
        Ok(Self {
            remaining: Arc::new(Mutex::new((bytes, operations))),
        })
    }

    /// Charge attempted operations, including byte-budget denials. Bytes charged
    /// for an attempted transfer are not refunded on underlying I/O failure.
    pub fn charge(&self, bytes: u64) -> Result<()> {
        let mut remaining = self
            .remaining
            .lock()
            .map_err(|_| StorageError::Poisoned)?;
        remaining.1 = remaining
            .1
            .checked_sub(1)
            .ok_or(StorageError::ResourceLimit)?;
        remaining.0 = remaining
            .0
            .checked_sub(bytes)
            .ok_or(StorageError::ResourceLimit)?;
        Ok(())
    }
}

static NEXT_VIEW_ID: AtomicU64 = AtomicU64::new(1);

/// Process-local identity for an exact selected device view. The caller supplies
/// the selected partition/source and a shared budget; opening a new selection
/// never reuses an ID. Generation changes invalidate existing views and cursors.
/// Coherent snapshots still require separately verified immutable acquisition.
#[derive(Clone)]
pub struct ReadView {
    source: Arc<dyn BlockDevice>,
    len: u64,
    generation: u64,
    id: u64,
    budget: ReadBudget,
}

impl ReadView {
    pub fn new(source: Arc<dyn BlockDevice>, budget: ReadBudget) -> Result<Self> {
        validate_device(source.as_ref())?;
        if source.capabilities().writable {
            return Err(StorageError::ReadOnly);
        }
        let id = NEXT_VIEW_ID
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| StorageError::ResourceLimit)?;
        Ok(Self {
            len: source.geometry().len(),
            generation: source.generation(),
            source,
            id,
            budget,
        })
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    fn check_generation(&self) -> Result<()> {
        if self.generation != self.source.generation() {
            return Err(StorageError::StaleGeneration);
        }
        Ok(())
    }

    pub fn cursor(&self) -> Result<BoundedReader> {
        self.check_generation()?;
        Ok(BoundedReader {
            view: self.clone(),
            position: 0,
        })
    }
}

/// Read + Seek bridge for upstream parsers. Independent cursors share the
/// view's cumulative budget. This does not bound parser heap allocation or CPU.
pub struct BoundedReader {
    view: ReadView,
    position: u64,
}

impl BoundedReader {
    /// Compatibility entry point for a single controlled consumer.
    pub fn new(source: Arc<dyn BlockDevice>, bytes: u64, ops: u64) -> io::Result<Self> {
        let budget = ReadBudget::new(bytes, ops).map_err(io::Error::other)?;
        ReadView::new(source, budget)
            .and_then(|view| view.cursor())
            .map_err(io::Error::other)
    }

    pub fn view_id(&self) -> u64 {
        self.view.id()
    }
}

impl Read for BoundedReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.view.check_generation().map_err(io::Error::other)?;
        let count = (self.view.len - self.position)
            .min(out.len() as u64)
            .min(1024 * 1024);
        self.view.budget.charge(count).map_err(io::Error::other)?;
        if count == 0 {
            return Ok(0);
        }
        let count = usize::try_from(count).map_err(io::Error::other)?;
        self.view
            .source
            .read_exact_at(self.position, &mut out[..count])
            .map_err(io::Error::other)?;
        self.view.check_generation().map_err(io::Error::other)?;
        self.position += count as u64;
        Ok(count)
    }
}

impl Seek for BoundedReader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.view.check_generation().map_err(io::Error::other)?;
        self.view.budget.charge(0).map_err(io::Error::other)?;
        let next = match from {
            SeekFrom::Start(value) => i128::from(value),
            SeekFrom::End(delta) => i128::from(self.view.len) + i128::from(delta),
            SeekFrom::Current(delta) => i128::from(self.position) + i128::from(delta),
        };
        let next = u64::try_from(next)
            .ok()
            .filter(|value| *value <= self.view.len)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek outside partition"))?;
        self.view.check_generation().map_err(io::Error::other)?;
        self.position = next;
        Ok(next)
    }
}
