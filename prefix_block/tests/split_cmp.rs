//! Regression tests for comparator-aware `prefix_block` encoding and lookups under
//! zero-escape 13-byte MVCC Split key ordering.

use core::{cmp::Ordering, error::Error};

use prefix_block::{Block, BlockBuilder, BlockRef};

type TestResult = Result<(), Box<dyn Error>>;

fn mvcc_split(k: &[u8]) -> usize {
  k.len().saturating_sub(13)
}

fn split_mvcc_cmp(a: &[u8], b: &[u8]) -> Ordering {
  let sa = mvcc_split(a);
  let sb = mvcc_split(b);
  a[..sa].cmp(&b[..sb]).then_with(|| a[sa..].cmp(&b[sb..]))
}

fn mvcc_key(user_key: &[u8], ts: u64) -> Vec<u8> {
  let mut out = Vec::with_capacity(user_key.len() + 13);
  out.extend_from_slice(user_key);
  out.extend_from_slice(&(!ts).to_be_bytes());
  out.extend_from_slice(&(!0_u32).to_be_bytes());
  out.push(0x01);
  out
}

#[test]
fn split_cmp_handles_prefix_keys_a_and_ab_across_restarts() -> TestResult {
  let mut builder = BlockBuilder::with_restart_interval(4);
  let mut expected: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();

  // Mix `b"a"`, `b"a\x00"`, `b"a\x00\x01"`, and `b"ab"` across >16 entries (4+ restart groups).
  for ver in (10_u64..=16).rev() {
    let k = mvcc_key(b"a", ver);
    let v = format!("a@{ver}").into_bytes();
    builder.push_with_cmp(&k, &v, split_mvcc_cmp)?;
    expected.push((k, v));
  }
  for ver in (10_u64..=15).rev() {
    let k = mvcc_key(b"a\x00", ver);
    let v = format!("a0@{ver}").into_bytes();
    builder.push_with_cmp(&k, &v, split_mvcc_cmp)?;
    expected.push((k, v));
  }
  for ver in (10_u64..=15).rev() {
    let k = mvcc_key(b"ab", ver);
    let v = format!("ab@{ver}").into_bytes();
    builder.push_with_cmp(&k, &v, split_mvcc_cmp)?;
    expected.push((k, v));
  }

  // Pushing an out-of-order key under Split comparator must fail.
  assert!(
    builder
      .push_with_cmp(&mvcc_key(b"a", 99), b"bad", split_mvcc_cmp)
      .is_err()
  );

  let raw = builder.finish();
  let block = Block::from_bytes(raw.clone().into_boxed_slice())?;
  let view = BlockRef::from_bytes(&raw)?;

  for (k, v) in &expected {
    assert_eq!(block.get_with_cmp(k, split_mvcc_cmp), Some(v.as_slice()));
    assert_eq!(view.get_with_cmp(k, split_mvcc_cmp), Some(v.as_slice()));
    let mut cur = block.seek_with_cmp(k, split_mvcc_cmp);
    assert!(cur.valid());
    assert_eq!(cur.key(), Some(k.as_slice()));
    assert_eq!(cur.val(), Some(v.as_slice()));
    assert!(cur.advance() || k == &expected[expected.len() - 1].0);
  }

  // Seek just past `b"a"` must land on `b"a\x00@15"` via `lower_bound_with_cmp` and `seek_with_cmp`.
  let after_a = mvcc_key(b"a", 0);
  let first_a0 = &expected[7];
  assert_eq!(
    view.lower_bound_with_cmp(&after_a, split_mvcc_cmp),
    Some(first_a0.1.as_slice())
  );
  let cur_after_a = view.seek_with_cmp(&after_a, split_mvcc_cmp);
  assert_eq!(cur_after_a.key(), Some(first_a0.0.as_slice()));
  Ok(())
}
