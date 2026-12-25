use prefix_block::{Block, BlockBuilder, BlockRef, Error, ScanState};

const FOOTER_LEN: usize = 24;

fn collect_cursor(view: BlockRef<'_>) -> Vec<(Vec<u8>, Vec<u8>)> {
  let mut out = Vec::with_capacity(view.len());
  let mut cur = view.iter();
  while cur.valid() {
    let key = cur.key().expect("valid cursor has key").to_vec();
    let val = cur.val().expect("valid cursor has val").to_vec();
    out.push((key, val));
    cur.advance();
  }
  out
}

fn scan_all_owned(blk: &Block, state: &mut ScanState) -> Vec<(Vec<u8>, Vec<u8>)> {
  blk.start_scan(state);
  let mut out = Vec::with_capacity(blk.len());
  while let Some((k, v)) = blk.next_from(state).unwrap() {
    out.push((k.to_vec(), v.to_vec()));
  }
  assert_eq!(blk.next_from(state), Ok(None));
  out
}

fn scan_all_ref(view: &BlockRef<'_>, state: &mut ScanState) -> Vec<(Vec<u8>, Vec<u8>)> {
  view.start_scan(state);
  let mut out = Vec::with_capacity(view.len());
  while let Some((k, v)) = view.next_from(state).unwrap() {
    out.push((k.to_vec(), v.to_vec()));
  }
  assert_eq!(view.next_from(state), Ok(None));
  out
}

#[test]
fn scan_state_requires_start_scan_and_handles_empty_block() {
  let empty = BlockBuilder::new().finish();
  let empty_owned = Block::from_bytes(empty.clone().into_boxed_slice()).unwrap();
  let empty_ref = BlockRef::from_bytes(&empty).unwrap();

  let mut single_b = BlockBuilder::with_restart_interval(1);
  single_b.push(b"only-key", b"only-val").unwrap();
  let single_raw = single_b.finish();
  let single_owned = Block::from_bytes(single_raw.clone().into_boxed_slice()).unwrap();
  let single_ref = BlockRef::from_bytes(&single_raw).unwrap();

  // Uninitialized default ScanState must fail explicitly on both empty and non-empty blocks.
  let mut state = ScanState::default();
  assert_eq!(empty_owned.next_from(&mut state), Err(Error::InvalidLayout));
  assert_eq!(empty_ref.next_from(&mut state), Err(Error::InvalidLayout));
  assert_eq!(
    single_owned.next_from(&mut state),
    Err(Error::InvalidLayout)
  );
  assert_eq!(single_ref.next_from(&mut state), Err(Error::InvalidLayout));

  // Empty block initialized via start_scan yields Ok(None), while non-empty still rejects reuse without start_scan.
  empty_owned.start_scan(&mut state);
  assert_eq!(empty_owned.next_from(&mut state), Ok(None));
  assert_eq!(
    single_owned.next_from(&mut state),
    Err(Error::InvalidLayout)
  );

  empty_ref.start_scan(&mut state);
  assert_eq!(empty_ref.next_from(&mut state), Ok(None));
  assert_eq!(single_ref.next_from(&mut state), Err(Error::InvalidLayout));
}

#[test]
fn scan_state_matches_cursor_across_restarts_intervals_and_single_key() {
  let mut state = ScanState::default();

  for (interval, entries) in [
    (1_u16, vec![(b"solo".to_vec(), Vec::new())]),
    (
      1_u16,
      vec![
        (b"k0".to_vec(), b"v0".to_vec()),
        (b"k1".to_vec(), b"v1".to_vec()),
        (b"k2".to_vec(), b"v2".to_vec()),
      ],
    ),
    (
      2_u16,
      vec![
        (b"a/1".to_vec(), b"1".to_vec()),
        (b"a/2".to_vec(), Vec::new()),
        (b"b/1".to_vec(), b"3".to_vec()),
      ],
    ),
  ] {
    let mut builder = BlockBuilder::with_restart_interval(interval);
    for (k, v) in &entries {
      builder.push(k, v).unwrap();
    }
    let raw = builder.finish();
    let owned = Block::from_bytes(raw.clone().into_boxed_slice()).unwrap();
    let borrowed = BlockRef::from_bytes(&raw).unwrap();
    let cursor_entries = collect_cursor(borrowed);
    assert_eq!(cursor_entries, entries);
    assert_eq!(scan_all_owned(&owned, &mut state), cursor_entries);
    assert_eq!(scan_all_ref(&borrowed, &mut state), cursor_entries);
  }

  // >64 KiB Elias-Fano restart block with interval=4 and 16.
  for interval in [4_u16, 16_u16] {
    let mut big_b = BlockBuilder::with_restart_interval(interval);
    let mut big_expected = Vec::with_capacity(1200);
    for idx in 0..1200_usize {
      let k = format!("scan/tenant-{:02}/item-{idx:05}", idx / 32).into_bytes();
      let v = if idx % 13 == 0 {
        Vec::new()
      } else {
        format!("val-{idx:05}-{}", "x".repeat(64)).into_bytes()
      };
      big_b.push(&k, &v).unwrap();
      big_expected.push((k, v));
    }
    let big_raw = big_b.finish();
    assert!(big_raw.len() > u16::MAX as usize);
    let big_owned = Block::from_bytes(big_raw.clone().into_boxed_slice()).unwrap();
    let big_ref = BlockRef::from_bytes(&big_raw).unwrap();

    let cursor_entries = collect_cursor(big_ref);
    assert_eq!(cursor_entries, big_expected);
    assert_eq!(scan_all_owned(&big_owned, &mut state), cursor_entries);
    assert_eq!(scan_all_ref(&big_ref, &mut state), cursor_entries);
  }
}

#[test]
fn scan_state_rejects_bidirectional_and_same_count_cross_block_mismatch() {
  let mut big_b = BlockBuilder::with_restart_interval(4);
  for idx in 0..64_usize {
    big_b
      .push(
        format!("big/k-{idx:04}").as_bytes(),
        format!("big-val-{idx:04}-padding").as_bytes(),
      )
      .unwrap();
  }
  let big_owned = Block::from_bytes(big_b.finish().into_boxed_slice()).unwrap();

  let mut short3_b = BlockBuilder::with_restart_interval(2);
  for (k, v) in [(b"a/1", b"v1"), (b"a/2", b"v2"), (b"b/3", b"v3")] {
    short3_b.push(k, v).unwrap();
  }
  let short3_owned = Block::from_bytes(short3_b.finish().into_boxed_slice()).unwrap();

  let mut long3_b = BlockBuilder::with_restart_interval(2);
  for (k, v) in [
    (b"c/0001".as_slice(), b"longer-value-0001".as_slice()),
    (b"c/0002".as_slice(), b"longer-value-0002".as_slice()),
    (b"d/0003".as_slice(), b"longer-value-0003".as_slice()),
  ] {
    long3_b.push(k, v).unwrap();
  }
  let long3_owned = Block::from_bytes(long3_b.finish().into_boxed_slice()).unwrap();
  assert_eq!(short3_owned.len(), long3_owned.len());

  let mut state = ScanState::default();

  // big -> small mismatch and reverse small -> big mismatch.
  big_owned.start_scan(&mut state);
  assert_eq!(
    short3_owned.next_from(&mut state),
    Err(Error::InvalidLayout)
  );
  assert_eq!(big_owned.next_from(&mut state), Err(Error::InvalidLayout));

  short3_owned.start_scan(&mut state);
  assert_eq!(big_owned.next_from(&mut state), Err(Error::InvalidLayout));

  // Same entry_cnt (3) with block_b.data_len > block_a.data_len after advancing 1 entry.
  short3_owned.start_scan(&mut state);
  assert_eq!(
    short3_owned.next_from(&mut state).unwrap(),
    Some((b"a/1".as_slice(), b"v1".as_slice()))
  );
  assert_eq!(long3_owned.next_from(&mut state), Err(Error::InvalidLayout));
  assert_eq!(
    short3_owned.next_from(&mut state),
    Err(Error::InvalidLayout)
  );

  // Reverse same entry_cnt mismatch: larger data_len -> smaller data_len.
  long3_owned.start_scan(&mut state);
  assert_eq!(
    long3_owned.next_from(&mut state).unwrap(),
    Some((b"c/0001".as_slice(), b"longer-value-0001".as_slice()))
  );
  assert_eq!(
    short3_owned.next_from(&mut state),
    Err(Error::InvalidLayout)
  );
}

#[test]
fn scan_state_rejects_restart_misalignment_trailing_bytes_and_invalidates_on_error() {
  // 1. Restart offset misalignment where the truncated landing byte happens to be `0x00`.
  let mut b = BlockBuilder::with_restart_interval(2);
  let e0_k = b"grp/00".to_vec();
  let e0_v = b"val-00".to_vec();
  let e1_k = b"grp/01".to_vec();
  let e1_v = vec![b'a', b'b', b'c', b'd', 0x00, b'f', b'g', b'h'];
  let e2_k = b"grp/02".to_vec();
  let e2_v = b"val-02".to_vec();
  b.push(&e0_k, &e0_v).unwrap();
  b.push(&e1_k, &e1_v).unwrap();
  b.push(&e2_k, &e2_v).unwrap();

  let mut misalign_raw = b.finish();
  let e0_len = 3 + e0_k.len() + e0_v.len();
  // e1 header: shared_len=5 (1B), suffix_len=1 (1B), val_len=8 (1B) at e0_len + 2.
  assert_eq!(misalign_raw[e0_len + 2], 8);
  // Shortening val_len to 4 lands entry1.next_offset at e1_v[4] == 0x00, before restarts[1].
  misalign_raw[e0_len + 2] = 4;

  let misalign_blk = Block::from_bytes(misalign_raw.into_boxed_slice()).unwrap();
  let mut cur = misalign_blk.iter();
  assert!(cur.advance());
  assert!(!cur.advance());

  let mut st = ScanState::default();
  misalign_blk.start_scan(&mut st);
  assert_eq!(
    misalign_blk.next_from(&mut st).unwrap(),
    Some((e0_k.as_slice(), e0_v.as_slice()))
  );
  assert_eq!(
    misalign_blk.next_from(&mut st).unwrap(),
    Some((e1_k.as_slice(), &e1_v[..4]))
  );
  assert_eq!(misalign_blk.next_from(&mut st), Err(Error::CorruptEntry));
  // Calling next_from again after error must stay invalidated rather than re-decoding offset.
  assert_eq!(misalign_blk.next_from(&mut st), Err(Error::InvalidLayout));

  // 2. Single-key block with unconsumed trailing bytes after entry 0.
  let mut single_b = BlockBuilder::with_restart_interval(4);
  single_b.push(b"solo-k", b"abcdef").unwrap();
  let mut trailing_raw = single_b.finish();
  assert_eq!(trailing_raw[2], 6);
  trailing_raw[2] = 4;
  let trailing_blk = Block::from_bytes(trailing_raw.into_boxed_slice()).unwrap();
  trailing_blk.start_scan(&mut st);
  assert_eq!(trailing_blk.next_from(&mut st), Err(Error::CorruptEntry));
  assert_eq!(trailing_blk.next_from(&mut st), Err(Error::InvalidLayout));

  // Clean start_scan recovers from prior error state.
  let mut ok_b = BlockBuilder::new();
  ok_b.push(b"ok", b"yes").unwrap();
  let ok_blk = Block::from_bytes(ok_b.finish().into_boxed_slice()).unwrap();
  ok_blk.start_scan(&mut st);
  assert_eq!(
    ok_blk.next_from(&mut st).unwrap(),
    Some((b"ok".as_slice(), b"yes".as_slice()))
  );
  assert_eq!(ok_blk.next_from(&mut st), Ok(None));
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
  assert_eq!(blk_shared.next_from(&mut st), Err(Error::InvalidLayout));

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
  assert_eq!(blk_span.next_from(&mut st), Err(Error::InvalidLayout));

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
  assert_eq!(blk_varint.next_from(&mut st), Err(Error::InvalidLayout));
}
