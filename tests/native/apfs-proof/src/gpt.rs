//! Controlled GPT candidate wrapper. No fallback, mutation or raw device access.
use gptman::GPTHeader;
use std::collections::BTreeSet;
use std::io::{self, Read, Seek, SeekFrom};

#[derive(Debug, Eq, PartialEq)]
pub struct Partition {
    pub index: u32,
    pub start_lba: u64,
    pub sectors: u64,
    pub type_guid: [u8; 16],
    pub unique_guid: [u8; 16],
    pub raw_name: [u8; 72],
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid or unsupported strict GPT")
}

/// Controlled 512-byte-sector GPT revision 1, 128-byte entries, at most 4096
/// entries. Both copies must be valid and identical; no repair/fallback.
/// The caller must provide a stable, bounded reader of the selected image.
pub fn discover_gpt<R: Read + Seek>(
    reader: &mut R,
    image_bytes: u64,
    sector: u64,
) -> io::Result<Vec<Partition>> {
    if sector != 512 || !image_bytes.is_multiple_of(sector) || image_bytes < 68 * sector {
        return Err(invalid());
    }
    if reader.seek(SeekFrom::End(0))? != image_bytes {
        return Err(invalid());
    }
    let last = image_bytes / sector - 1;
    let mut mbr = [0; 512];
    reader.seek(SeekFrom::Start(0))?;
    reader.read_exact(&mut mbr)?;
    let protected = u32::try_from(last.min(u64::from(u32::MAX))).map_err(io::Error::other)?;
    // Only the standard first-slot protective MBR is supported; reject hybrid.
    if mbr[510..] != [0x55, 0xaa]
        || mbr[446] != 0
        || mbr[450] != 0xee
        || mbr[454..458] != 1_u32.to_le_bytes()
        || mbr[458..462] != protected.to_le_bytes()
        || mbr[462..510].iter().any(|&b| b != 0)
    {
        return Err(invalid());
    }
    reader.seek(SeekFrom::Start(sector))?;
    let primary = GPTHeader::read_from(reader).map_err(io::Error::other)?;
    reader.seek(SeekFrom::Start(last * sector))?;
    let backup = GPTHeader::read_from(reader).map_err(io::Error::other)?;
    let count = primary.number_of_partition_entries;
    if !(1..=4096).contains(&count)
        || primary.size_of_partition_entry != 128
        || backup.size_of_partition_entry != 128
        || backup.number_of_partition_entries != count
        || primary.primary_lba != 1
        || primary.backup_lba != last
        || backup.primary_lba != last
        || backup.backup_lba != 1
        || primary.reserved != [0; 4]
        || backup.reserved != [0; 4]
        || primary.disk_guid == [0; 16]
        || primary.disk_guid != backup.disk_guid
        || primary.first_usable_lba != backup.first_usable_lba
        || primary.last_usable_lba != backup.last_usable_lba
        || primary.partition_entry_array_crc32 != backup.partition_entry_array_crc32
        || primary.partition_entry_lba != 2
    {
        return Err(invalid());
    }
    let array_bytes = u64::from(count) * 128;
    let array_sectors = array_bytes.div_ceil(sector);
    let backup_start = last.checked_sub(array_sectors).ok_or_else(invalid)?;
    if backup.partition_entry_lba != backup_start
        || primary.first_usable_lba < 2 + array_sectors
        || primary.first_usable_lba > primary.last_usable_lba
        || primary.last_usable_lba >= backup_start
    {
        return Err(invalid());
    }
    // All unchecked upstream seek arithmetic and allocation sizes are now bounded.
    let entries = primary.read_partitions(reader, sector).map_err(io::Error::other)?;
    let secondary = backup.read_partitions(reader, sector).map_err(io::Error::other)?;
    if entries != secondary || entries.len() != count as usize {
        return Err(invalid());
    }
    // Retain exact raw name bytes, including any non-Unicode UTF-16.
    let mut raw = vec![0; array_bytes as usize];
    let mut raw_backup = vec![0; raw.len()];
    reader.seek(SeekFrom::Start(2 * sector))?;
    reader.read_exact(&mut raw)?;
    reader.seek(SeekFrom::Start(backup_start * sector))?;
    reader.read_exact(&mut raw_backup)?;
    if raw != raw_backup {
        return Err(invalid());
    }
    let mut parts = Vec::new();
    let mut ids = BTreeSet::new();
    for (i, entry) in entries.iter().enumerate() {
        if !entry.is_used() {
            continue;
        }
        if entry.unique_partition_guid == [0; 16]
            || !ids.insert(entry.unique_partition_guid)
            || entry.starting_lba < primary.first_usable_lba
            || entry.ending_lba > primary.last_usable_lba
            || entry.ending_lba < entry.starting_lba
        {
            return Err(invalid());
        }
        let raw_name = raw[i * 128 + 56..i * 128 + 128]
            .try_into()
            .map_err(|_| invalid())?;
        parts.push(Partition {
            index: i as u32 + 1,
            start_lba: entry.starting_lba,
            sectors: entry.ending_lba - entry.starting_lba + 1,
            type_guid: entry.partition_type_guid,
            unique_guid: entry.unique_partition_guid,
            raw_name,
        });
    }
    let mut ranges: Vec<_> = parts
        .iter()
        .map(|p| (p.start_lba, p.start_lba + p.sectors))
        .collect();
    ranges.sort_unstable();
    if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
        return Err(invalid());
    }
    Ok(parts)
}
