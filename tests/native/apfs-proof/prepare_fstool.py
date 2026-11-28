"""Prepare the one reviewed fstool 0.5.4 read-side patch in a disposable directory.

No registry cache, committed lock, writer source, or filesystem image is modified.
The published crate's SHA-256 and the exact upstream source blob are pinned.
"""
import argparse
import hashlib
import os
import tarfile
from pathlib import Path

CRATE_SHA256 = "d3d7c7d42941820c9bd638a04ad817d77c72dd3ec864c20452872e134aad79e6"
SOURCE_BLOB = "a750a4475b7d7813159edff014faf78f138fa894"
VERSION = "fstool-0.5.4"


def replace_once(source, old, new):
    if source.count(old) != 1:
        raise ValueError("Expected exactly one pinned source fragment")
    return source.replace(old, new, 1)


def prepare(destination):
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    archives = list((cargo_home / "registry/cache").glob(f"*/{VERSION}.crate"))
    if len(archives) != 1:
        raise ValueError("Fetch the exact locked crate into a clean Cargo cache first")
    archive = archives[0]
    with archive.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != CRATE_SHA256:
            raise ValueError("Unexpected crate archive digest")
    destination.mkdir()
    with tarfile.open(archive, "r:gz") as package:
        package.extractall(destination, filter="data")
    crate = destination / VERSION
    source = crate / "src/fs/exfat/hosted.rs"
    raw = source.read_bytes()
    blob = hashlib.sha1(f"blob {len(raw)}\0".encode() + raw).hexdigest()
    if blob != SOURCE_BLOB:
        raise ValueError("Published source differs from the reviewed upstream blob")
    text = raw.decode("utf-8")
    text = replace_once(text, """        let dir_cluster = self.resolve_dir(dev, path)?;
        // For directories we don't know the byte length up-front; read
        // the whole cluster chain (directories are not marked NoFatChain
        // in practice — they grow via the FAT).
        let bytes = self.read_chain_bytes(dev, dir_cluster, false, None)?;""",
                        """        let (_, bytes) = self.read_directory(dev, &split_path(path))?;""")
    # The root has no Stream Extension; each named directory does. Reuse
    # existing bounded cluster readers, preserving flags and exact length.
    begin = text.index("    /// Resolve \u0060path\u0060 to the cluster number of the named directory.")
    finish = text.index("    /// Case-insensitive name comparison", begin)
    text = text[:begin] + """    /// Resolve and read a directory, retaining the Stream Extension.
    /// The root alone has no directory entry carrying these fields.
    fn read_directory(
        &self,
        dev: &mut dyn BlockDevice,
        parts: &[&str],
    ) -> Result<(u32, Vec<u8>)> {
        let mut cluster = self.boot.first_cluster_of_root_directory;
        let mut bytes = self.read_chain_bytes(dev, cluster, false, None)?;
        for part in parts {
            let next = iter_file_sets(&bytes)?
                .into_iter()
                .find(|e| self.name_matches(&e.name_utf16, part))
                .ok_or_else(|| crate::Error::InvalidArgument(format!(
                    "exfat: no such directory {part:?}"
                )))?;
            if !next.is_directory {
                return Err(crate::Error::InvalidArgument(format!(
                    "exfat: {part:?} is not a directory"
                )));
            }
            let cb = self.boot.bytes_per_cluster() as u64;
            if next.first_cluster < 2
                || next.data_length == 0
                || next.valid_data_length != next.data_length
                || next.data_length % cb != 0
                || next.data_length / cb > self.boot.cluster_count as u64
            {
                return Err(crate::Error::InvalidImage(
                    "exfat: invalid directory stream geometry".into(),
                ));
            }
            cluster = next.first_cluster;
            bytes = self.read_chain_bytes(
                dev, cluster, next.no_fat_chain(), Some(next.data_length)
            )?;
            if bytes.len() as u64 != next.data_length {
                return Err(crate::Error::InvalidImage(
                    "exfat: truncated directory stream".into(),
                ));
            }
        }
        Ok((cluster, bytes))
    }

    /// Resolve an entry and its containing directory, using the same reader
    /// as directory listing. Does not change writer directory allocation.
    fn resolve_entry(&self, dev: &mut dyn BlockDevice, path: &str) -> Result<(FileEntrySet, u32)> {
        let parts = split_path(path);
        let (last, prefix) = parts.split_last().ok_or_else(|| {
            crate::Error::InvalidArgument("exfat: cannot resolve root as a file entry".into())
        })?;
        let (cluster, bytes) = self.read_directory(dev, prefix)?;
        let found = iter_file_sets(&bytes)?
            .into_iter()
            .find(|e| self.name_matches(&e.name_utf16, last))
            .ok_or_else(|| crate::Error::InvalidArgument(format!(
                "exfat: no such entry {last:?} under {path:?}"
            )))?;
        Ok((found, cluster))
    }

""" + text[finish:]
    source.write_bytes(text.encode("utf-8"))
    print("fstool original crate:", CRATE_SHA256)
    print("fstool original hosted.rs Git blob:", blob)
    print("fstool patched hosted.rs SHA-256:", hashlib.sha256(source.read_bytes()).hexdigest())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    prepare(parser.parse_args().destination)
