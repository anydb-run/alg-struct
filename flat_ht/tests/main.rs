use flat_ht::{FlatGroupTable, FlatMultiMap, match_byte, match_byte_scalar};

fn splitmix(x: u64) -> u64 {
  let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
  z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
  z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
  z ^ (z >> 31)
}

#[test]
fn simd_match_byte_parity() {
  let group = [
    0x80, 0x01, 0x7F, 0x80, 0x01, 0x42, 0x00, 0x7F, 0x80, 0x11, 0x22, 0x01, 0x80, 0x7F, 0x33, 0x00,
  ];
  for needle in 0..=255u8 {
    assert_eq!(
      match_byte(&group, needle),
      match_byte_scalar(&group, needle)
    );
  }
}

#[test]
fn multimap_chains_growth_and_collisions() {
  let mut map = FlatMultiMap::new(0);
  let mut batch = Vec::new();
  for i in 0..50_000u64 {
    if i % 17 == 0 {
      batch.push(None);
    } else {
      batch.push(Some(splitmix(i % 2_000)));
    }
  }
  map.push_many(&batch).unwrap();
  assert_eq!(map.len(), batch.len());

  for key_id in 0..2_000u64 {
    let h = splitmix(key_id);
    let actual: Vec<u32> = map.probe(h).collect();
    let expected: Vec<u32> = batch
      .iter()
      .enumerate()
      .rev()
      .filter_map(|(idx, opt)| (*opt == Some(h)).then_some(idx as u32))
      .collect();
    assert_eq!(actual, expected);
  }

  let query_li: Vec<u64> = (0..100).map(splitmix).collect();
  let mut out = vec![None; 100];
  map.probe_batch(&query_li, &mut out);
  for (i, &h) in query_li.iter().enumerate() {
    assert_eq!(out[i], map.lookup(h));
  }

  map.clear();
  assert!(map.is_empty());
  assert_eq!(map.distinct_len(), 0);
  assert_eq!(map.lookup(splitmix(1)), None);
}

#[test]
fn group_table_distinct_and_collisions() {
  let mut tab = FlatGroupTable::new(4);
  let mut key_li: Vec<u64> = Vec::new();
  // Force identical H2 fingerprints across colliding hashes to exercise full equality checks.
  for i in 0..1_000u64 {
    let h = i;
    let (gid, inserted) = tab
      .find_or_insert(h, |id| key_li[id as usize] == i)
      .unwrap();
    assert!(inserted);
    assert_eq!(gid as usize, key_li.len());
    key_li.push(i);
  }
  for i in 0..1_000u64 {
    let (gid, inserted) = tab
      .find_or_insert(i, |id| key_li[id as usize] == i)
      .unwrap();
    assert!(!inserted);
    assert_eq!(gid as usize, i as usize);
    assert_eq!(tab.find(i, |id| key_li[id as usize] == i), Some(gid));
  }
  assert_eq!(tab.len(), 1_000);
  assert_eq!(tab.find(999_999, |_| true), None);
}
