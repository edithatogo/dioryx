mod support;

use dioryx_storage::{BlockDevice, CapturedImage, FileDevice, SourceConsistency, StorageError};
use std::fs::OpenOptions;
use std::sync::Arc;
use support::TempFile;

#[test]
fn read_only_is_not_a_snapshot() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = TempFile::new(&[0x42; 512])?;
    let device = FileDevice::open_best_effort(&fixture.path, 512)?;
    assert_eq!(device.consistency(), SourceConsistency::BestEffortLive);
    assert!(!device.capabilities().writable);
    assert!(device.writable().is_none());
    Ok(())
}

#[test]
fn external_change_invalidates_view_permanently() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = TempFile::new(&[0x42; 512])?;
    let device = FileDevice::open_best_effort(&fixture.path, 512)?;
    let generation = device.generation();
    let mut out = [0; 4];
    device.read_exact_at(0, &mut out)?;
    assert_eq!(out, [0x42; 4]);
    let writer = OpenOptions::new().write(true).open(&fixture.path)?;
    writer.set_len(1024)?;
    writer.sync_all()?;
    assert_ne!(device.generation(), generation);
    assert!(matches!(
        device.read_exact_at(0, &mut out),
        Err(StorageError::StaleGeneration)
    ));
    writer.set_len(512)?;
    writer.sync_all()?;
    assert!(matches!(
        device.read_exact_at(0, &mut out),
        Err(StorageError::StaleGeneration)
    ));
    Ok(())
}

#[test]
fn immutable_owned_bytes_are_bounded_and_read_only() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = vec![0x13; 512];
    let image = CapturedImage::new(Arc::from(bytes.clone()), 512, 512)?;
    bytes[0] = 0x29;
    assert_eq!(image.consistency(), SourceConsistency::ImmutableBytes);
    let mut out = [0; 4];
    image.read_exact_at(0, &mut out)?;
    assert_eq!(out, [0x13; 4]);
    assert!(image.writable().is_none());
    assert!(matches!(
        image.read_exact_at(510, &mut out),
        Err(StorageError::OutOfBounds)
    ));
    assert!(matches!(
        CapturedImage::new(Arc::from(bytes), 512, 511),
        Err(StorageError::ResourceLimit)
    ));
    Ok(())
}
