use arena_btree::{ArenaBTree, ArenaErr};

#[test]
fn error_traits_display_and_clone_debug() {
  let overflow_msg = format!("{}", ArenaErr::OffsetOverflow);
  let slice_msg = format!("{}", ArenaErr::SliceTooLarge);
  assert!(!overflow_msg.is_empty());
  assert!(!slice_msg.is_empty());
  assert_ne!(overflow_msg, slice_msg);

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
  assert!(!format!("{tree:?}").is_empty());
  assert!(!format!("{:?}", tree.iter()).is_empty());
}

#[test]
fn slice_too_large_rejected_without_mutation() {
  let mut tree = ArenaBTree::new();
  let huge = vec![0u8; u32::MAX as usize];

  assert_eq!(tree.try_insert(&huge, None), Err(ArenaErr::SliceTooLarge));
  assert!(tree.is_empty());

  if let Err(err) = tree.try_insert(b"ok", Some(b"val")) {
    panic!("unexpected insert error: {err}");
  }
  assert_eq!(
    tree.try_insert(b"k2", Some(&huge)),
    Err(ArenaErr::SliceTooLarge)
  );
  assert_eq!(
    tree.try_insert(b"ok", Some(&huge)),
    Err(ArenaErr::SliceTooLarge)
  );
  assert_eq!(tree.len(), 1);
  assert_eq!(tree.get(b"ok"), Some(Some(b"val".as_slice())));
}

#[test]
fn offset_overflow_rejected_atomically() {
  let half = vec![0u8; 1 << 31];
  let mut tree = ArenaBTree::with_capacity((1 << 31) + 64);

  if let Err(err) = tree.try_insert(b"a", Some(&half)) {
    panic!("initial 2GiB insert failed: {err}");
  }
  assert_eq!(tree.len(), 1);

  // Inserting another 2GiB entry exceeds u32::MAX total arena bytes and must fail atomically.
  assert_eq!(
    tree.try_insert(b"b", Some(&half)),
    Err(ArenaErr::OffsetOverflow)
  );
  assert_eq!(tree.len(), 1);
  assert_eq!(tree.get(b"b"), None);
  let Some(Some(a_val)) = tree.get(b"a") else {
    panic!("missing key 'a' after failed insert");
  };
  assert_eq!(a_val.len(), 1 << 31);

  // Shrinking an existing live slot works in place without growing the arena.
  if let Err(err) = tree.try_insert(b"a", Some(b"small")) {
    panic!("in-place shrink failed: {err}");
  }
  assert_eq!(tree.get(b"a"), Some(Some(b"small".as_slice())));

  // Expanding 'a' beyond the shortened slot must fail cleanly without corrupting 'a'.
  assert_eq!(
    tree.try_insert(b"a", Some(&half)),
    Err(ArenaErr::OffsetOverflow)
  );
  assert_eq!(tree.get(b"a"), Some(Some(b"small".as_slice())));
}
