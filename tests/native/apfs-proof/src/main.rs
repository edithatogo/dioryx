#![forbid(unsafe_code)]
use apfs::{ApfsVolume, EntryKind};
use dioryx_apfs_proof::BoundedReader;
use dioryx_storage::FileDevice;
use dioryx_volumes::SliceDevice;
use std::fmt::Write as _;
use std::io::{self, Read};
use std::sync::Arc;

fn hex(bytes: &[u8]) -> Result<String, std::fmt::Error> {
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut result, "{byte:02x}")?;
    }
    Ok(result)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 || args[1] != "live-uncompressed" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "controlled live-uncompressed fixture only; no snapshot or other mode",
        )
        .into());
    }
    let offset: u64 = args[3].parse()?;
    let length: u64 = args[4].parse()?;
    let device = Arc::new(FileDevice::open(&args[2], 512)?);
    let slice = Arc::new(SliceDevice::new(device, offset, length)?);
    let reader = BoundedReader::new(slice, 256 * 1024 * 1024, 100_000)?;
    let mut volume = ApfsVolume::open(reader)?;
    let entries = volume.list_directory("/example")?;
    if entries.len() != 6 {
        return Err(io::Error::other("unexpected directory cardinality").into());
    }
    for entry in entries {
        if !matches!(entry.kind, EntryKind::File)
            || entry.name.is_empty()
            || entry.name.contains('/')
            || entry.name == "."
            || entry.name == ".."
            || entry.size > 4097
        {
            return Err(io::Error::other("unsupported entry in controlled fixture").into());
        }
        let path = format!("/example/{}", entry.name);
        let stat = volume.stat(&path)?;
        if stat.size != entry.size {
            return Err(io::Error::other("inconsistent metadata").into());
        }
        // Streaming API rejects decmpfs; the controlled proof never decodes it.
        let mut bytes = Vec::new();
        volume.open_file(&path)?.take(4098).read_to_end(&mut bytes)?;
        if bytes.len() as u64 != entry.size {
            return Err(io::Error::other("content length differs from metadata").into());
        }
        println!(
            "{}\t{}\t{}\t{}\t{}",
            hex(entry.name.as_bytes())?,
            entry.size,
            stat.mode,
            entry.modify_time,
            hex(&bytes)?
        );
    }
    Ok(())
}
