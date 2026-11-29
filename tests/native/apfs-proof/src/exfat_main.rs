#![forbid(unsafe_code)]
use dioryx_apfs_proof::{ReadOnlyFstoolDevice, hex};
use dioryx_storage::{BlockDevice, FileDevice};
use dioryx_volumes::SliceDevice;
use fstool::fs::{EntryKind, exfat::Exfat};
use std::io::{self, Read};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if !matches!(args.len(), 3 | 5) || !matches!(args[1].as_str(), "read-only" | "feature-fragmented") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "controlled read-only exFAT fixture only",
        )
        .into());
    }
    let source: Arc<dyn BlockDevice> = Arc::new(FileDevice::open(&args[2], 512)?);
    let selected: Arc<dyn BlockDevice> = if args.len() == 5 {
        Arc::new(SliceDevice::new(source, args[3].parse()?, args[4].parse()?)?)
    } else {
        source
    };
    let mut device = ReadOnlyFstoolDevice::new(selected, 256 * 1024 * 1024, 100_000)?;
    let volume = Exfat::open(&mut device).map_err(|err| io::Error::other(format!("open: {err}")))?;
    if args[1] == "feature-fragmented" {
        let entries = volume.list_path(&mut device, "/")?;
        let entry = entries
            .iter()
            .find(|entry| entry.name == "fragmented.bin" && matches!(entry.kind, EntryKind::Regular))
            .ok_or_else(|| io::Error::other("missing fragmented native file"))?;
        if entry.size != 32768 {
            return Err(io::Error::other("unexpected fragmented file size").into());
        }
        let mut bytes = Vec::new();
        volume
            .open_file_reader(&mut device, "/fragmented.bin")?
            .take(32769)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 != entry.size {
            return Err(io::Error::other("fragmented output length mismatch").into());
        }
        println!("{}\t{}\t-\t-\t{}", hex(entry.name.as_bytes())?, entry.size, hex(&bytes)?);
        return Ok(());
    }
    let entries = volume.list_path(&mut device, "/example").map_err(|err| io::Error::other(format!("list: {err}")))?;
    if entries.len() != 6 {
        return Err(io::Error::other(format!("unexpected directory cardinality: {}", entries.len())).into());
    }
    for entry in entries {
        if !matches!(entry.kind, EntryKind::Regular)
            || entry.name.is_empty()
            || entry.name.contains('/')
            || entry.name == "."
            || entry.name == ".."
            || entry.size > 4097
        {
            return Err(io::Error::other("unsupported entry in controlled fixture").into());
        }
        let path = format!("/example/{}", entry.name);
        let mut bytes = Vec::new();
        volume
            .open_file_reader(&mut device, &path)
            .map_err(|err| io::Error::other(format!("open file {path}: {err}")))?
            .take(4098)
            .read_to_end(&mut bytes)
            .map_err(|err| io::Error::other(format!("read file {path}: {err}")))?;
        if bytes.len() as u64 != entry.size {
            return Err(io::Error::other("content length differs from metadata").into());
        }
        // exFAT does not carry POSIX permission bits or APFS nanosecond timestamps.
        println!(
            "{}\t{}\t-\t-\t{}",
            hex(entry.name.as_bytes())?,
            entry.size,
            hex(&bytes)?
        );
    }
    Ok(())
}
