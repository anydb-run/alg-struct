use prefix_block::{Block, BlockBuilder, BlockRef, Error, ScanState};

const FOOTER_LEN: usize = 24;

#[test]
fn scan_state_empty_and_uninitialized_defaults_cleanly() {
  let empty = BlockBuilder::new().finish();
  let owned = Block::from_bytes(empty.clone().into_boxed_slice()).unwrap();
  let borrowed = BlockRef::from_bytes(&empty).unwrap();

  let mut state = ScanState::default();
  assert_eq!(owned.next_from(&mut state), Ok(None));
  assert_eq!(borrowed.next_from(&mut state), Ok(None));

  owned.start_scan(&mut state);
  assert_eq!(owned.next_from(&mut state), Ok(None));
  borrowed.start_scan(&mut state);
  assert_eq!(borrowed.next_from(&mut state), Ok(None));
}

#[test]
fn scan_state_matches_cursor_across_restarts_and_reuse() {
  let mut big_b = BlockBuilder::with_restart_interval(4);
  let mut big_expected = Vec::with_capacity(1024);
  for idx in 0..1024_usize {
    let k = format!("scan/tenant-{:02}/item-{idx:05}", idx / 32).into_bytes();
    let v = if idx % 13 == 0 {
      Vec::new()
    } else {
      format!("val-{idx:05}-{}", "x".repeat(48)).into_bytes()
    };
    big_b.push(&k, &v).unwrap();
    big_expected.push((k, v));
  }
  let big_raw = big_b.finish();
  assert!(big_raw.len() > u16::MAX as usize);
  let big_owned = Block::from_bytes(big_raw.clone().into_boxed_slice()).unwrap();
  let big_ref = BlockRef::from_bytes(&big_raw).unwrap();

  let mut state = ScanState::default();
  big_owned.start_scan(&mut state);
  let mut got_owned = Vec::with_capacity(big_expected.len());
  while let Some((k, v)) = big_owned.next_from(&mut state).unwrap() {
    got_owned.push((k.to_vec(), v.to_vec()));
  }
  assert_eq!(got_owned, big_expected);
  assert_eq!(big_owned.next_from(&mut state), Ok(None));

  // Reuse the same ScanState across BlockRef and then a smaller u16-restart block.
  big_ref.start_scan(&mut state);
  let mut got_ref = Vec::with_capacity(big_expected.len());
  while let Some((k, v)) = big_ref.next_from(&mut state).unwrap() {
    got_ref.push((k.to_vec(), v.to_vec()));
  }
  assert_eq!(got_ref, big_expected);

  let mut small_b = BlockBuilder::with_restart_interval(2);
  let small_expected = vec![
    (b"alpha/1".to_vec(), b"v1".to_vec()),
    (b"alpha/2".to_vec(), b"v2".to_vec()),
    (b"beta/3".to_vec(), b"v3".to_vec()),
  ];
  for (k, v) in &small_expected {
    small_b.push(k, v).unwrap();
  }
  let small_raw = small_b.finish();
  let small_owned = Block::from_bytes(small_raw.into_boxed_slice()).unwrap();

  // Mismatched ScanState without start_scan fails cleanly instead of misreading bounds.
  big_owned.start_scan(&mut state);
  assert_eq!(small_owned.next_from(&mut state), Err(Error::Truncated));

  small_owned.start_scan(&mut state);
  let mut got_small = Vec::with_capacity(small_expected.len());
  while let Some((k, v)) = small_owned.next_from(&mut state).unwrap() {
    got_small.push((k.to_vec(), v.to_vec()));
  }
  assert_eq!(got_small, small_expected);
}

#[test]
fn scan_state_rejects_corrupt_midstream_shared_prefix_and_truncated_span() {
  let mut b = BlockBuilder::with_restart_interval(4);
  b.push(b"prefix/key-0001", b"val-01").unwrap();
  b.push(b"prefix/key-0002", b"val-02").unwrap();
  b.push(b"prefix/key-0003", b"val-03").unwrap();
  let base_raw = b.finish();
  let footer_off = base_raw.len() - FOOTER_LEN;
  let data_len = u32::from_le_bytes(
    base_raw[footer_off + 12..footer_off + 16]
      .try_into()
      .unwrap(),
  ) as usize;

  // Locate entry 1 immediately after entry 0 (`shared=0, suffix=15, val=6`).
  let entry1_off = 3 + 15 + 6;
  assert!(entry1_off + 3 < data_len);

  // 1. Corrupt entry 1 shared_len to exceed previous key length (`15`).
  let mut bad_shared = base_raw.clone();
  assert_eq!(bad_shared[entry1_off], 14);
  bad_shared[entry1_off] = 127;
  let blk_shared = Block::from_bytes(bad_shared.into_boxed_slice()).unwrap();
  let mut st = ScanState::default();
  blk_shared.start_scan(&mut st);
  assert_eq!(
    blk_shared.next_from(&mut st).unwrap(),
    Some((b"prefix/key-0001".as_slice(), b"val-01".as_slice()))
  );
  assert_eq!(blk_shared.next_from(&mut st), Err(Error::CorruptEntry));

  // 2. Corrupt entry 1 val_len so payload span overflows `data_len`.
  let mut bad_span = base_raw.clone();
  assert_eq!(bad_span[entry1_off + 2], 6);
  bad_span[entry1_off + 2] = 127;
  let blk_span = Block::from_bytes(bad_span.into_boxed_slice()).unwrap();
  blk_span.start_scan(&mut st);
  assert_eq!(
    blk_span.next_from(&mut st).unwrap(),
    Some((b"prefix/key-0001".as_slice(), b"val-01".as_slice()))
  );
  assert_eq!(blk_span.next_from(&mut st), Err(Error::CorruptEntry));

  // 3. Corrupt entry 2 varint (non-canonical continuation) is rejected by decode_entry/decode_u32.
  let entry2_off = entry1_off + 3 + 1 + 6;
  let mut bad_varint = base_raw;
  bad_varint[entry2_off] = 0x80;
  bad_varint[entry2_off + 1] = 0x00;
  let blk_varint = Block::from_bytes(bad_varint.into_boxed_slice()).unwrap();
  blk_varint.start_scan(&mut st);
  assert_eq!(
    blk_varint.next_from(&mut st).unwrap(),
    Some((b"prefix/key-0001".as_slice(), b"val-01".as_slice()))
  );
  assert_eq!(
    blk_varint.next_from(&mut st).unwrap(),
    Some((b"prefix/key-0002".as_slice(), b"val-02".as_slice()))
  );
  assert_eq!(blk_varint.next_from(&mut st), Err(Error::CorruptEntry));
}
