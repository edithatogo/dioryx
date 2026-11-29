use dioryx_semantics::RawName;
use dioryx_vfs::{DirectoryEntry, DirectoryListing, FsError, NodeId, NodeKind, Result};

fn dir(mount: u64, object: u128, generation: u64) -> NodeId {
    NodeId {
        mount,
        object,
        generation,
    }
}

fn entries(directory: NodeId) -> Vec<DirectoryEntry> {
    (0..3)
        .map(|i| DirectoryEntry {
            name: RawName::Bytes(vec![b'a' + i]),
            id: dir(directory.mount, 100 + u128::from(i), directory.generation),
            kind: NodeKind::File,
        })
        .collect()
}

#[test]
fn pagination_is_bounded_complete_and_preserves_raw_names() -> Result<()> {
    let directory = dir(1, 8, 2);
    let listing = DirectoryListing::new(directory, entries(directory), 3, 255)?;
    let first = listing.page(directory, None, 2)?;
    assert_eq!(first.entries.len(), 2);
    assert_eq!(first.entries[0].name, RawName::Bytes(vec![b'a']));
    let last = listing.page(directory, first.next_cookie, 2)?;
    assert_eq!(last.entries.len(), 1);
    assert_eq!(last.entries[0].name, RawName::Bytes(vec![b'c']));
    assert_eq!(last.next_cookie, None);
    assert!(matches!(
        listing.page(directory, None, 0),
        Err(FsError::Limit)
    ));
    assert!(matches!(
        listing.page(directory, None, 4097),
        Err(FsError::Limit)
    ));
    assert!(matches!(
        DirectoryListing::new(directory, entries(directory), 2, 255),
        Err(FsError::Limit)
    ));
    Ok(())
}

#[test]
fn foreign_stale_and_out_of_range_cookies_are_rejected() -> Result<()> {
    let directory = dir(1, 8, 2);
    let a = DirectoryListing::new(directory, entries(directory), 3, 255)?;
    let b = DirectoryListing::new(directory, entries(directory), 3, 255)?;
    let cookie = a.page(directory, None, 1)?.next_cookie;
    assert!(cookie.is_some());
    assert!(matches!(
        a.page(dir(1, 8, 3), cookie, 1),
        Err(FsError::StaleCookie)
    ));
    assert!(matches!(
        a.page(dir(1, 9, 2), cookie, 1),
        Err(FsError::StaleCookie)
    ));
    assert!(matches!(
        b.page(directory, cookie, 1),
        Err(FsError::StaleCookie)
    ));
    assert!(matches!(
        a.page(directory, Some(u64::MAX), 1),
        Err(FsError::StaleCookie)
    ));
    Ok(())
}

#[test]
fn directory_snapshot_rejects_duplicate_names_and_foreign_nodes() -> Result<()> {
    let directory = dir(1, 8, 2);
    let mut duplicate = entries(directory);
    duplicate[1].name = duplicate[0].name.clone();
    assert!(DirectoryListing::new(directory, duplicate, 3, 255).is_err());
    let mut foreign = entries(directory);
    foreign[1].id.mount = 99;
    assert!(DirectoryListing::new(directory, foreign, 3, 255).is_err());
    Ok(())
}
