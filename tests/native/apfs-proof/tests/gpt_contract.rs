#![cfg(feature = "gpt-reader")]

use dioryx_apfs_proof::discover_gpt;
use gptman::{GPT, GPTPartitionEntry};
use std::io::Cursor;

const SECTOR: u64 = 512;
const SECTORS: u64 = 4096;

// Structural invariant fixture only; not native filesystem evidence.
fn table() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut image = Cursor::new(vec![0; (SECTOR * SECTORS) as usize]);
    let mut gpt = GPT::new_from(&mut image, SECTOR, [1; 16])?;
    gpt[1] = GPTPartitionEntry {
        partition_type_guid: [2; 16],
        unique_partition_guid: [3; 16],
        starting_lba: 128,
        ending_lba: 255,
        attribute_bits: 0,
        partition_name: "first".into(),
    };
    gpt[2] = GPTPartitionEntry {
        partition_type_guid: [4; 16],
        unique_partition_guid: [5; 16],
        starting_lba: 512,
        ending_lba: 1023,
        attribute_bits: 0,
        partition_name: "second".into(),
    };
    GPT::write_protective_mbr_into(&mut image, SECTOR)?;
    gpt.write_into(&mut image)?;
    Ok(image.into_inner())
}

#[test]
fn both_tables_produce_the_same_checked_ranges() -> Result<(), Box<dyn std::error::Error>> {
    let image = table()?;
    let parts = discover_gpt(&mut Cursor::new(image), SECTOR * SECTORS, SECTOR)?;
    assert_eq!(parts.len(), 2);
    assert_eq!((parts[0].index, parts[0].start_lba, parts[0].sectors), (1, 128, 128));
    assert_eq!((parts[1].index, parts[1].start_lba, parts[1].sectors), (2, 512, 512));
    Ok(())
}

#[test]
fn corrupt_primary_backup_and_array_never_fall_back()
-> Result<(), Box<dyn std::error::Error>> {
    let image = table()?;
    // Exact corruption of the signature or the entry array in a disposable
    // structural image; the valid copy cannot waive the invalid copy.
    for offset in [512, (SECTORS - 1) * SECTOR, 2 * SECTOR, (SECTORS - 33) * SECTOR] {
        let mut bad = image.clone();
        bad[offset as usize] ^= 1;
        assert!(discover_gpt(&mut Cursor::new(bad), SECTOR * SECTORS, SECTOR).is_err());
    }
    assert!(discover_gpt(&mut Cursor::new(image), SECTOR * (SECTORS - 1), SECTOR).is_err());
    Ok(())
}

#[test]
fn hybrid_mbr_never_passes() -> Result<(), Box<dyn std::error::Error>> {
    let mut image = table()?;
    image[466] = 0x83;
    assert!(discover_gpt(&mut Cursor::new(image), SECTOR * SECTORS, SECTOR).is_err());
    Ok(())
}


#[test]
fn valid_crcs_do_not_waive_partition_semantics() -> Result<(), Box<dyn std::error::Error>> {
    use gptman::GPTHeader;
    use std::io::{Seek, SeekFrom};

    for case in 0..3 {
        let mut image = Cursor::new(table()?);
        image.seek(SeekFrom::Start(SECTOR))?;
        let mut primary = GPTHeader::read_from(&mut image)?;
        let mut entries = primary.read_partitions(&mut image, SECTOR)?;
        image.seek(SeekFrom::Start((SECTORS - 1) * SECTOR))?;
        let mut backup = GPTHeader::read_from(&mut image)?;
        match case {
            0 => entries[1].starting_lba = 200,
            1 => entries[1].unique_partition_guid = entries[0].unique_partition_guid,
            _ => entries[1].ending_lba = SECTORS,
        }
        // Header writer recomputes both CRCs without the GPT::write_into
        // semantic gate. This deliberately constructs invalid structural cases.
        primary.write_into(&mut image, SECTOR, &entries)?;
        backup.write_into(&mut image, SECTOR, &entries)?;
        assert!(discover_gpt(&mut image, SECTOR * SECTORS, SECTOR).is_err());
    }
    Ok(())
}
