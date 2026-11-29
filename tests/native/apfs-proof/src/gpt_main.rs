#![forbid(unsafe_code)]
use dioryx_apfs_proof::{discover_gpt, hex};
use dioryx_storage::{BlockDevice, BoundedReader, FileDevice};
use std::io;
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 2 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "controlled GPT image required").into());
    }
    let source = Arc::new(FileDevice::open(&args[1], 512)?);
    let size = source.geometry().len();
    let mut reader = BoundedReader::new(source, 4 * 1024 * 1024, 40_000)?;
    let parts = discover_gpt(&mut reader, size, 512)?;
    for p in parts {
        println!("{}\t{}\t{}\t{}\t{}", p.index, p.start_lba, p.sectors,
                 hex(&p.type_guid)?, hex(&p.raw_name)?);
    }
    Ok(())
}
