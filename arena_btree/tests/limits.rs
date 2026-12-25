use arena_btree::{ArenaBTree, ArenaErr};

#[test]
fn error_traits_display_and_clone_debug() {
  assert_eq!(
    ArenaErr::OffsetOverflow.to_string(),
    "arena byte offset exceeds u32 capacity"
  );
  assert_eq!(
    ArenaErr::SliceTooLarge.to_string(),
    "slice length exceeds arena entry limit"
  );

  let err_ref: &dyn core::error::Error = &ArenaErr::OffsetOverflow;
  assert!(err_ref.source().is_none());

  let mut tree = ArenaBTree::new();
  if let Err(err) = tree.try_insert(b"alpha", Some(b"1")) {
    panic!("unexpected insert error: {err}");
  }
  let mut cloned = tree.clone();
  if let Err(err) = cloned.try_insert(b"beta", Some(b"2")) {
    panic!("unexpected clone insert error: {err}");
  }

  assert_eq!(tree.len(), 1);
  assert_eq!(cloned.len(), 2);
  assert_eq!(
    format!("{tree:?}"),
    "ArenaBTree { len: 1, arena_bytes: 6, dead_bytes: 0, leaf_count: 1, height: 1 }"
  );
  assert_eq!(
    format!("{:?}", tree.iter()),
    "ArenaRangeIter { pos: Some((0, 0)), reverse: false }"
  );
}

#[test]
fn slice_len_boundary_validation() {
  assert_eq!(ArenaBTree::validate_slice_len(0), Ok(()));
  assert_eq!(
    ArenaBTree::validate_slice_len((u32::MAX as usize) - 1),
    Ok(())
  );
  assert_eq!(
    ArenaBTree::validate_slice_len(u32::MAX as usize),
    Err(ArenaErr::SliceTooLarge)
  );
  assert_eq!(
    ArenaBTree::validate_slice_len(usize::MAX),
    Err(ArenaErr::SliceTooLarge)
  );
}

#[test]
fn offset_overflow_rejected_atomically_and_reclaimed_by_compact() {
  let mut tree = ArenaBTree::with_max_arena_bytes(64, 64);

  // 1-byte key + 40-byte value = 41 bytes (fits within 64-byte arena limit).
  if let Err(err) = tree.try_insert(b"a", Some(&[1u8; 40])) {
    panic!("initial bounded insert failed: {err}");
  }
  assert_eq!(tree.len(), 1);
  assert_eq!(tree.dead_bytes(), 0);

  // Inserting another 31-byte entry exceeds 64 bytes and must fail atomically.
  assert_eq!(
    tree.try_insert(b"b", Some(&[2u8; 30])),
    Err(ArenaErr::OffsetOverflow)
  );
  assert_eq!(tree.len(), 1);
  assert_eq!(tree.get(b"b"), None);
  assert_eq!(tree.get(b"a"), Some(Some([1u8; 40].as_slice())));
  assert_eq!(tree.dead_bytes(), 0);

  // Shrinking an existing live slot works in place even near the arena limit.
  if let Err(err) = tree.try_insert(b"a", Some(b"small")) {
    panic!("in-place shrink failed: {err}");
  }
  assert_eq!(tree.get(b"a"), Some(Some(b"small".as_slice())));
  assert_eq!(tree.dead_bytes(), 35);

  // Expanding 'a' beyond the shortened slot must fail atomically without corrupting 'a'.
  assert_eq!(
    tree.try_insert(b"a", Some(&[3u8; 30])),
    Err(ArenaErr::OffsetOverflow)
  );
  assert_eq!(tree.get(b"a"), Some(Some(b"small".as_slice())));
  assert_eq!(tree.dead_bytes(), 35);

  // Compacting reclaims the 35 dead bytes so subsequent inserts fit within the 64-byte cap.
  tree.compact();
  assert_eq!(tree.dead_bytes(), 0);
  if let Err(err) = tree.try_insert(b"b", Some(&[2u8; 30])) {
    panic!("post-compact insert failed: {err}");
  }
  assert_eq!(tree.len(), 2);
  assert_eq!(tree.get(b"a"), Some(Some(b"small".as_slice())));
  assert_eq!(tree.get(b"b"), Some(Some([2u8; 30].as_slice())));
}
