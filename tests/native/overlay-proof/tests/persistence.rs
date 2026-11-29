use dioryx_overlay_proof::{FaultBackend, FaultSwitch};
use redb::{Database, Durability, ReadableDatabase, ReadableTable, TableDefinition};
use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const BLOCKS: TableDefinition<u64, &[u8]> = TableDefinition::new("blocks");
const GENERATION: TableDefinition<u64, u64> = TableDefinition::new("generation");
static NEXT: AtomicU64 = AtomicU64::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> io::Result<Self> {
        for _ in 0..64 {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("dioryx-overlay-proof-{}-{id}", std::process::id()));
            match std::fs::create_dir(&dir) {
                Ok(()) => return Ok(Self(dir)),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        }
        Err(io::Error::other("scratch path attempts exhausted"))
    }

    fn path(&self) -> PathBuf {
        self.0.join("store.redb")
    }

    fn create(&self) -> io::Result<File> {
        OpenOptions::new().read(true).write(true).create_new(true).open(self.path())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn commit(db: &Database, generation: u64, value: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut tx = db.begin_write()?;
    tx.set_durability(Durability::Immediate)?;
    {
        let mut blocks = tx.open_table(BLOCKS)?;
        blocks.insert(0, value)?;
        let mut meta = tx.open_table(GENERATION)?;
        meta.insert(0, generation)?;
    }
    tx.commit()?;
    Ok(())
}

fn observed(path: &Path) -> Result<(u64, Vec<u8>), Box<dyn std::error::Error>> {
    let db = Database::open(path)?;
    let tx = db.begin_read()?;
    let meta = tx.open_table(GENERATION)?;
    let generation = meta.get(0)?.ok_or_else(|| io::Error::other("missing generation"))?.value();
    let blocks = tx.open_table(BLOCKS)?;
    let bytes = blocks.get(0)?.ok_or_else(|| io::Error::other("missing block"))?.value().to_vec();
    Ok((generation, bytes))
}

#[test]
fn acknowledged_payload_and_generation_reopen_together() -> Result<(), Box<dyn std::error::Error>> {
    let scratch = Scratch::new()?;
    let control = FaultSwitch::default();
    {
        let backend = FaultBackend::new(scratch.create()?, control.clone())?;
        let db = Database::builder().create_with_backend(backend)?;
        commit(&db, 1, &[1; 512])?;
        {
            let tx = db.begin_write()?;
            let mut blocks = tx.open_table(BLOCKS)?;
            blocks.insert(0, &[2; 512][..])?;
            // Drop without commit: neither payload nor generation may become visible.
        }
        assert!(control.writes() > 0);
        assert!(control.syncs() > 0);
        db.close()?;
    }
    assert_eq!(observed(&scratch.path())?, (1, vec![1; 512]));
    Ok(())
}

#[test]
fn failed_actual_store_sync_does_not_acknowledge_commit() -> Result<(), Box<dyn std::error::Error>> {
    let scratch = Scratch::new()?;
    let control = FaultSwitch::default();
    {
        let backend = FaultBackend::new(scratch.create()?, control.clone())?;
        let db = Database::builder().create_with_backend(backend)?;
        commit(&db, 1, &[1; 512])?;
        control.deny_sync();
        assert!(commit(&db, 2, &[2; 512]).is_err());
        assert!(control.rejected_syncs() > 0);
        // Once a commit is uncertain, drop the database instead of retrying.
        drop(db);
    }
    let (generation, bytes) = observed(&scratch.path())?;
    // Failure may have persisted either complete transaction; it must not
    // return mismatched data/generation or lose the acknowledged generation.
    assert!((generation == 1 && bytes == vec![1; 512]) || (generation == 2 && bytes == vec![2; 512]));
    Ok(())
}
