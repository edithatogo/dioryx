#![forbid(unsafe_code)]
use apfs::{ApfsVolume, EntryKind};
use dioryx_apfs_proof::{BoundedReader, hex};
use dioryx_storage::FileDevice;
use dioryx_volumes::SliceDevice;
use std::io::{self, Read};
use std::sync::Arc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 || !matches!(args[1].as_str(), "live-uncompressed" | "feature-compressed" | "feature-stream-compressed") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "controlled live fixture only; no snapshot or other mode",
        )
        .into());
    }
    let offset: u64 = args[3].parse()?;
    let length: u64 = args[4].parse()?;
    let device = Arc::new(FileDevice::open(&args[2], 512)?);
    let slice = Arc::new(SliceDevice::new(device, offset, length)?);
    let reader = BoundedReader::new(slice, 256 * 1024 * 1024, 100_000)?;
    let mut volume = ApfsVolume::open(reader)?;
    if args[1] != "live-uncompressed" {
        let path = "/features/compressed.bin";
        let entries = volume.list_directory("/features")?;
        let entry = entries
            .iter()
            .find(|entry| entry.name == "compressed.bin" && matches!(entry.kind, EntryKind::File))
            .ok_or_else(|| io::Error::other("missing native compressed file"))?;
        let stat = volume.stat(path)?;
        if stat.size != 110592 || volume.get_xattr(path, "com.apple.decmpfs")?.is_none() {
            return Err(io::Error::other("native compressed file metadata mismatch").into());
        }
        if args[1] == "feature-stream-compressed" {
            // Exercise the actual upstream streaming API, never manufacture a denial.
            return match volume.open_file(path) {
                Err(err) => Err(io::Error::other(format!("compressed streaming unsupported: {err}")).into()),
                Ok(_) => Err(io::Error::other("unexpected compressed streaming success").into()),
            };
        }
        // Fixed-size output, controlled pinned source, process memory/time limits.
        // The upstream decoder may allocate internally; this is not hostile-image support.
        let mut bytes = vec![0; 110592];
        let mut output = io::Cursor::new(bytes.as_mut_slice());
        let count = volume.read_file_to(path, &mut output)?;
        if count != stat.size || output.position() != stat.size {
            return Err(io::Error::other("compressed output length mismatch").into());
        }
        println!(
            "{}\t{}\t{}\t{}\t{}",
            hex(entry.name.as_bytes())?,
            stat.size,
            stat.mode,
            entry.modify_time,
            hex(&bytes)?
        );
        return Ok(());
    }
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
