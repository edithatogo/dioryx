use dioryx_storage::{
    BlockDevice, CapturedImage, Geometry, ReadBudget, ReadView, StorageCapabilities, StorageError,
    WritableBlockDevice,
};
use std::io::{Read, Seek, SeekFrom};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

#[test]
fn nested_work_draws_parent_budget() -> Result<(), Box<dyn std::error::Error>> {
    let source = Arc::new(CapturedImage::new(Arc::from([0x42; 16]), 1, 16)?);
    let budget = ReadBudget::new(6, 8)?;
    let view = ReadView::new(source.clone(), budget.clone())?;
    let other = ReadView::new(source, budget)?;
    assert_ne!(view.id(), other.id());
    let mut a = view.cursor()?;
    let mut b = view.cursor()?;
    assert_eq!(a.view_id(), b.view_id());
    let mut output = [0; 3];
    a.read_exact(&mut output)?;
    assert_eq!(output, [0x42; 3]);
    b.read_exact(&mut output)?;
    assert!(a.read(&mut output[..1]).is_err());
    assert!(other.cursor()?.read(&mut output[..1]).is_err());
    assert_eq!(a.stream_position()?, 3);
    Ok(())
}

#[test]
fn operation_budget_is_shared_and_cannot_be_reset_by_new_cursor()
-> Result<(), Box<dyn std::error::Error>> {
    let source = Arc::new(CapturedImage::new(Arc::from([0; 16]), 1, 16)?);
    let view = ReadView::new(source, ReadBudget::new(16, 2)?)?;
    let mut a = view.cursor()?;
    let mut b = view.cursor()?;
    a.seek(SeekFrom::Start(1))?;
    b.seek(SeekFrom::Start(2))?;
    assert!(view.cursor()?.read(&mut [0; 1]).is_err());
    assert!(a.seek(SeekFrom::Start(0)).is_err());
    Ok(())
}

struct Changing {
    geometry: Geometry,
    generation: AtomicU64,
}

impl BlockDevice for Changing {
    fn geometry(&self) -> Geometry {
        self.geometry
    }

    fn capabilities(&self) -> StorageCapabilities {
        StorageCapabilities::READ_ONLY
    }

    fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    fn read_exact_at(&self, offset: u64, output: &mut [u8]) -> Result<(), StorageError> {
        self.geometry.check_range(offset, output.len())?;
        output.fill(0x42);
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn writable(&self) -> Option<&dyn WritableBlockDevice> {
        None
    }
}

#[test]
fn stale_view_rejects_new_cursor_and_inflight_read() -> Result<(), Box<dyn std::error::Error>> {
    let source = Arc::new(Changing {
        geometry: Geometry::new(16, 1, 1)?,
        generation: AtomicU64::new(0),
    });
    let view = ReadView::new(source.clone(), ReadBudget::new(16, 8)?)?;
    let mut cursor = view.cursor()?;
    assert!(cursor.read(&mut [0; 4]).is_err());
    assert!(view.cursor().is_err());
    assert!(cursor.seek(SeekFrom::Start(0)).is_err());
    let newer = ReadView::new(source, ReadBudget::new(16, 8)?)?;
    assert_ne!(view.id(), newer.id());
    Ok(())
}
