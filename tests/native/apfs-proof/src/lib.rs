#![forbid(unsafe_code)]
//! Controlled-fixture adapter; not an admitted production backend.

pub use dioryx_storage::BoundedReader;

#[cfg(feature = "exfat-reader")]
use dioryx_storage::BlockDevice;
#[cfg(feature = "exfat-reader")]
use std::io::{self, Read, Seek, SeekFrom};
#[cfg(feature = "exfat-reader")]
use std::sync::Arc;

pub fn hex(bytes: &[u8]) -> Result<String, std::fmt::Error> {
    use std::fmt::Write as _;
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut result, "{byte:02x}")?;
    }
    Ok(result)
}

#[cfg(feature = "exfat-reader")]
pub struct ReadOnlyFstoolDevice {
    reader: BoundedReader,
    size: u64,
    sector: u32,
}

#[cfg(feature = "exfat-reader")]
impl ReadOnlyFstoolDevice {
    pub fn new(source: Arc<dyn BlockDevice>, bytes: u64, ops: u64) -> io::Result<Self> {
        let geometry = source.geometry();
        Ok(Self {
            reader: BoundedReader::new(source, bytes, ops)?,
            size: geometry.len(),
            sector: geometry.logical_sector(),
        })
    }

    fn denied() -> io::Error {
        io::Error::new(io::ErrorKind::PermissionDenied, "experimental read-only session")
    }
}

#[cfg(feature = "exfat-reader")]
impl Read for ReadOnlyFstoolDevice {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.reader.read(out)
    }
}

#[cfg(feature = "exfat-reader")]
impl Seek for ReadOnlyFstoolDevice {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.reader.seek(from)
    }
}

#[cfg(feature = "exfat-reader")]
impl std::io::Write for ReadOnlyFstoolDevice {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(Self::denied())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(Self::denied())
    }
}

#[cfg(feature = "exfat-reader")]
impl fstool::block::BlockDevice for ReadOnlyFstoolDevice {
    fn block_size(&self) -> u32 {
        self.sector
    }

    fn total_size(&self) -> u64 {
        self.size
    }

    fn write_at(&mut self, _offset: u64, _buf: &[u8]) -> fstool::Result<()> {
        Err(Self::denied().into())
    }

    fn zero_range(&mut self, _offset: u64, _len: u64) -> fstool::Result<()> {
        Err(Self::denied().into())
    }

    fn sync(&mut self) -> fstool::Result<()> {
        Err(Self::denied().into())
    }
}

#[cfg(feature = "gpt-reader")]
mod gpt;
#[cfg(feature = "gpt-reader")]
pub use gpt::{Partition, discover_gpt};
