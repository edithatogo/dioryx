use dioryx_apfs_proof::BoundedReader;
use dioryx_storage::{BlockDevice, Geometry, StorageCapabilities, StorageError, WritableBlockDevice};
use dioryx_volumes::SliceDevice;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;

struct Memory(Geometry);

impl BlockDevice for Memory {
    fn geometry(&self) -> Geometry {
        self.0
    }

    fn capabilities(&self) -> StorageCapabilities {
        StorageCapabilities::READ_ONLY
    }

    fn generation(&self) -> u64 {
        0
    }

    fn read_exact_at(&self, offset: u64, out: &mut [u8]) -> Result<(), StorageError> {
        self.geometry().check_range(offset, out.len())?;
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = (offset + i as u64) as u8;
        }
        Ok(())
    }

    fn writable(&self) -> Option<&dyn WritableBlockDevice> {
        None
    }
}

#[test]
fn partition_boundaries_and_checked_seeks() -> Result<(), Box<dyn std::error::Error>> {
    let source = Arc::new(Memory(Geometry::new(16, 1, 1)?));
    let slice = Arc::new(SliceDevice::new(source, 4, 8)?);
    let mut reader = BoundedReader::new(slice, 32, 16)?;
    let mut bytes = [0; 16];
    assert_eq!(reader.read(&mut bytes)?, 8);
    assert_eq!(&bytes[..8], &[4, 5, 6, 7, 8, 9, 10, 11]);
    assert_eq!(reader.read(&mut bytes)?, 0);
    assert!(reader.seek(SeekFrom::Current(1)).is_err());
    assert!(reader.seek(SeekFrom::End(-9)).is_err());
    assert_eq!(reader.stream_position()?, 8);
    assert_eq!(reader.seek(SeekFrom::End(-2))?, 6);
    assert_eq!(reader.read(&mut bytes)?, 2);
    assert_eq!(&bytes[..2], &[10, 11]);
    Ok(())
}

#[test]
fn byte_and_operation_limits_do_not_reset_on_seek() -> Result<(), Box<dyn std::error::Error>> {
    let mut reader = BoundedReader::new(Arc::new(Memory(Geometry::new(16, 1, 1)?)), 4, 5)?;
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    reader.seek(SeekFrom::Start(0))?;
    assert!(reader.read(&mut bytes[..1]).is_err());
    let mut reader = BoundedReader::new(Arc::new(Memory(Geometry::new(16, 1, 1)?)), 16, 2)?;
    reader.seek(SeekFrom::Start(1))?;
    reader.seek(SeekFrom::Start(2))?;
    assert!(reader.read(&mut bytes[..1]).is_err());
    Ok(())
}


struct Changing {
    geometry: Geometry,
    generation: std::sync::atomic::AtomicU64,
}

impl BlockDevice for Changing {
    fn geometry(&self) -> Geometry {
        self.geometry
    }

    fn capabilities(&self) -> StorageCapabilities {
        StorageCapabilities::READ_ONLY
    }

    fn generation(&self) -> u64 {
        self.generation.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn read_exact_at(&self, offset: u64, out: &mut [u8]) -> Result<(), StorageError> {
        self.geometry.check_range(offset, out.len())?;
        out.fill(0x42);
        self.generation.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    fn writable(&self) -> Option<&dyn WritableBlockDevice> {
        None
    }
}

#[test]
fn change_during_read_never_reports_success() -> Result<(), Box<dyn std::error::Error>> {
    let source = Arc::new(Changing {
        geometry: Geometry::new(16, 1, 1)?,
        generation: std::sync::atomic::AtomicU64::new(0),
    });
    let mut reader = BoundedReader::new(source, 16, 8)?;
    let mut bytes = [0; 4];
    assert!(reader.read(&mut bytes).is_err());
    assert!(reader.seek(SeekFrom::Start(0)).is_err());
    Ok(())
}


#[cfg(feature = "exfat-reader")]
#[test]
fn writer_enabled_engine_cannot_mutate_read_session() -> Result<(), Box<dyn std::error::Error>> {
    use dioryx_apfs_proof::ReadOnlyFstoolDevice;
    use fstool::block::BlockDevice as UpstreamDevice;
    use std::io::Write;
    let source = Arc::new(Memory(Geometry::new(16, 1, 1)?));
    let mut device = ReadOnlyFstoolDevice::new(source, 32, 32)?;
    let mut bytes = [0; 4];
    assert!(device.write(&[9]).is_err());
    assert!(device.flush().is_err());
    assert!(device.write_at(0, &[9]).is_err());
    assert!(device.zero_range(0, 4).is_err());
    assert!(device.sync().is_err());
    device.seek(SeekFrom::Start(0))?;
    device.read_exact(&mut bytes)?;
    assert_eq!(bytes, [0, 1, 2, 3]);
    Ok(())
}
