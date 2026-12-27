use core::error::Error;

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

  let err_ref: &dyn Error = &ArenaErr::OffsetOverflow;
  assert!(err_ref.source().is_none());

  let mut tree = ArenaBTree::new();
  assert_eq!(tree.try_insert(b"alpha", Some(b"1")), Ok(()));
  let mut cloned = tree.clone();
  assert_eq!(cloned.try_insert(b"beta", Some(b"2")), Ok(()));

  assert_eq!(tree.len(), 1);
  assert_eq!(tree.height(), 1);
  assert_eq!(cloned.len(), 2);

  let tree_dbg = format!("{tree:?}");
  assert!(tree_dbg.starts_with("ArenaBTree"));
  assert!(tree_dbg.contains("len: 1"));
  assert!(tree_dbg.contains("height: 1"));

  let iter_dbg = format!("{:?}", tree.iter());
  assert!(iter_dbg.starts_with("ArenaRangeIter"));
  assert!(iter_dbg.contains("reverse: false"));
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
  assert_eq!(tree.try_insert(b"a", Some(&[1u8; 40])), Ok(()));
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
  assert_eq!(tree.try_insert(b"a", Some(b"small")), Ok(()));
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
  assert_eq!(tree.try_insert(b"b", Some(&[2u8; 30])), Ok(()));
  assert_eq!(tree.len(), 2);
  assert_eq!(tree.get(b"a"), Some(Some(b"small".as_slice())));
  assert_eq!(tree.get(b"b"), Some(Some([2u8; 30].as_slice())));
}
