use dioryx_semantics::{Field, RawName, SemanticsPolicy, Timestamp, TimestampValue, Normalization};

#[test]
fn unknown_local_time_is_not_utc() -> Result<(), Box<dyn std::error::Error>> {
    let raw = 0x5421_7c00;
    let unknown = TimestampValue::UnknownLocal { raw: raw.into(), precision_ns: 2_000_000_000 };
    assert_eq!(unknown.utc(), None);
    let known = Timestamp::new(123, 0)?;
    let stored = TimestampValue::Known { instant: known, precision_ns: 1, offset_minutes: Some(0) };
    assert_eq!(stored.utc(), Some(known));
    Ok(())
}

#[test]
fn unsupported_differs_from_absent_metadata() {
    assert_ne!(Field::<u32>::Unsupported, Field::Absent);
    assert_ne!(Field::Stored(0_u32), Field::Synthesized(0));
    assert_eq!(Field::Stored(0_u32).stored(), Some(&0));
    assert_eq!(Field::Synthesized(0_u32).stored(), None);
}

#[test]
fn raw_names_survive_display_normalization_and_collision_is_detected()
-> Result<(), Box<dyn std::error::Error>> {
    let a = RawName::Bytes("é".as_bytes().to_vec());
    let b = RawName::Bytes("e\u{301}".as_bytes().to_vec());
    let policy = SemanticsPolicy { display_normalization: Normalization::Nfc, ..SemanticsPolicy::default() };
    assert_ne!(a, b);
    assert_eq!(policy.display_name(&a)?, policy.display_name(&b)?);
    assert!(policy.display_siblings(&[a.clone(), b]).is_err());
    assert_eq!(policy.display_siblings(&[a.clone()])?, ["é"]);
    assert_eq!(a, RawName::Bytes("é".as_bytes().to_vec()));
    Ok(())
}
