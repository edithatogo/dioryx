#![forbid(unsafe_code)]
//! Controlled-fixture adapter; not an admitted production backend.

use dioryx_storage::BlockDevice;
use std::io::{self, Read, Seek, SeekFrom};
use std::sync::Arc;

/// The caller owns an immutable controlled image. This adapter bounds I/O,
/// not parser heap allocations, CPU loops or external source modifications.
pub struct BoundedReader {
    source: Arc<dyn BlockDevice>,
    position: u64,
    len: u64,
    generation: u64,
    remaining_bytes: u64,
    remaining_ops: u64,
}

impl BoundedReader {
    pub fn new(source: Arc<dyn BlockDevice>, bytes: u64, ops: u64) -> io::Result<Self> {
        dioryx_storage::validate_device(source.as_ref()).map_err(io::Error::other)?;
        if source.capabilities().writable || bytes == 0 || ops == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "read-only source and positive budgets required",
            ));
        }
        Ok(Self {
            position: 0,
            len: source.geometry().len(),
            generation: source.generation(),
            source,
            remaining_bytes: bytes,
            remaining_ops: ops,
        })
    }

    fn charge_operation(&mut self) -> io::Result<()> {
        if self.generation != self.source.generation() {
            return Err(io::Error::other("source generation changed"));
        }
        self.remaining_ops = self
            .remaining_ops
            .checked_sub(1)
            .ok_or_else(|| io::Error::other("operation budget exhausted"))?;
        Ok(())
    }
}

impl Read for BoundedReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.charge_operation()?;
        let count = (self.len - self.position).min(out.len() as u64).min(1024 * 1024);
        self.remaining_bytes = self
            .remaining_bytes
            .checked_sub(count)
            .ok_or_else(|| io::Error::other("read budget exhausted"))?;
        if count == 0 {
            return Ok(0);
        }
        let count = usize::try_from(count).map_err(io::Error::other)?;
        self.source
            .read_exact_at(self.position, &mut out[..count])
            .map_err(io::Error::other)?;
        if self.generation != self.source.generation() {
            return Err(io::Error::other("source generation changed during read"));
        }
        self.position += count as u64;
        Ok(count)
    }
}

impl Seek for BoundedReader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.charge_operation()?;
        let next = match from {
            SeekFrom::Start(value) => i128::from(value),
            SeekFrom::End(delta) => i128::from(self.len) + i128::from(delta),
            SeekFrom::Current(delta) => i128::from(self.position) + i128::from(delta),
        };
        let next = u64::try_from(next)
            .ok()
            .filter(|value| *value <= self.len)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek outside partition"))?;
        self.position = next;
        Ok(next)
    }
}
