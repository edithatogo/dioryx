#![forbid(unsafe_code)]
//! Disposable store fault-injection candidate, not a production writer.
use redb::backends::FileBackend;
use redb::{BackendError, DatabaseError, StorageBackend};
use std::fs::File;
use std::io;
use std::ops::Bound;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[derive(Debug, Default)]
struct Counters {
    deny_sync: AtomicBool,
    writes: AtomicU64,
    syncs: AtomicU64,
    rejected_syncs: AtomicU64,
}

/// Persistent denial after arming; no one-shot success on retry.
#[derive(Clone, Debug, Default)]
pub struct FaultSwitch(Arc<Counters>);

impl FaultSwitch {
    pub fn deny_sync(&self) {
        self.0.deny_sync.store(true, Ordering::SeqCst);
    }

    pub fn writes(&self) -> u64 {
        self.0.writes.load(Ordering::SeqCst)
    }

    pub fn syncs(&self) -> u64 {
        self.0.syncs.load(Ordering::SeqCst)
    }

    pub fn rejected_syncs(&self) -> u64 {
        self.0.rejected_syncs.load(Ordering::SeqCst)
    }
}

/// Intercept actual redb storage operations while delegating file access and
/// all native locking to the upstream FileBackend. Tests own the scratch file.
#[derive(Debug)]
pub struct FaultBackend {
    inner: FileBackend,
    control: FaultSwitch,
}

impl FaultBackend {
    pub fn new(file: File, control: FaultSwitch) -> Result<Self, DatabaseError> {
        Ok(Self {
            inner: FileBackend::new(file)?,
            control,
        })
    }
}

impl StorageBackend for FaultBackend {
    fn len(&self) -> io::Result<u64> {
        self.inner.len()
    }

    fn read(&self, offset: u64, out: &mut [u8]) -> io::Result<()> {
        self.inner.read(offset, out)
    }

    fn set_len(&self, len: u64) -> io::Result<()> {
        self.inner.set_len(len)
    }

    fn sync_data(&self) -> io::Result<()> {
        self.control.0.syncs.fetch_add(1, Ordering::SeqCst);
        if self.control.0.deny_sync.load(Ordering::SeqCst) {
            self.control.0.rejected_syncs.fetch_add(1, Ordering::SeqCst);
            return Err(io::Error::other("injected actual-store sync failure"));
        }
        self.inner.sync_data()
    }

    fn write(&self, offset: u64, data: &[u8]) -> io::Result<()> {
        self.control.0.writes.fetch_add(1, Ordering::SeqCst);
        self.inner.write(offset, data)
    }

    fn close(&self) -> io::Result<()> {
        self.inner.close()
    }

    fn try_lock_range(&self, start: Bound<u64>, end: Bound<u64>) -> Result<bool, BackendError> {
        self.inner.try_lock_range(start, end)
    }

    fn try_lock_shared_range(&self, start: Bound<u64>, end: Bound<u64>) -> Result<bool, BackendError> {
        self.inner.try_lock_shared_range(start, end)
    }

    fn lock_range(&self, start: Bound<u64>, end: Bound<u64>) -> Result<(), BackendError> {
        self.inner.lock_range(start, end)
    }

    fn lock_shared_range(&self, start: Bound<u64>, end: Bound<u64>) -> Result<(), BackendError> {
        self.inner.lock_shared_range(start, end)
    }

    fn unlock_range(&self, start: Bound<u64>, end: Bound<u64>) -> Result<(), BackendError> {
        self.inner.unlock_range(start, end)
    }

    fn query_lock_range(&self, start: Bound<u64>, end: Bound<u64>) -> Result<bool, BackendError> {
        self.inner.query_lock_range(start, end)
    }
}
