use std::{collections::BTreeMap, iter};

use byte_ancestor::PrefixIndex;

#[test]
fn fallback_and_duplicate() {
  let index: PrefixIndex<_> = [("ab", 1), ("", 0), ("ab", 2), ("abcd", 3), ("abce", 4)]
    .into_iter()
    .collect();
  assert_eq!(index.matching(b"").last(), Some((0, &0)));
  assert_eq!(index.matching(b"abc").last(), Some((2, &2)));
  assert_eq!(
    index.matching(b"abcd").filter(|&(_, &v)| v != 3).last(),
    Some((2, &2))
  );
  let empty: PrefixIndex<u8> = iter::empty::<(&[u8], u8)>().collect();
  assert_eq!(empty.matching(b"x").next(), None);
}

#[test]
fn all_byte_and_nested_prefix_against_scan() {
  let mut map = BTreeMap::new();
  for head in 0..=u8::MAX {
    map.insert(vec![head], head);
    map.insert(vec![head, 0, 255, head], head);
    map.insert(vec![head, 0, 255, head, 1], head);
  }
  for len in 2..=512 {
    map.insert(vec![0; len], 0);
  }
  let index: PrefixIndex<_> = map.iter().rev().map(|(k, &v)| (k, v)).collect();
  for key in map.keys() {
    let extended = [key.as_slice(), &[255]].concat();
    for query in [key, &extended] {
      let expected: Vec<_> = map
        .iter()
        .filter(|(k, _)| query.starts_with(k))
        .map(|(k, v)| (k.len(), v))
        .collect();
      assert_eq!(index.matching(query).collect::<Vec<_>>(), expected);
    }
  }
}

#[test]
fn result_outlives_lookup_key_and_partial_edge_is_not_a_match() {
  let index: PrefixIndex<_> = [("abc", 1), ("abcdef", 2)].into_iter().collect();
  let hit = {
    let lookup = String::from("abcde");
    index.matching(lookup.as_bytes()).last()
  };
  assert_eq!(hit, Some((3, &1)));
  assert_eq!(index.matching(b"ab").next(), None);
  assert_eq!(index.matching(b"abcdxf").last(), hit);
}

#[test]
fn million_query_across_snapshot_rebuild() {
  // A deterministic, small alphabet creates overlapping prefixes as well as misses.
  let mut state = 0x1234_5678_9abc_def0_u64;
  let mut sample = || {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    (state & 0x0303_0303_0303_0303).to_le_bytes()
  };
  let mut table = BTreeMap::new();
  for round in 0..1000 {
    let key = sample();
    let len = usize::from(sample()[0]);
    if round % 3 == 0 {
      table.remove(&key[..len]);
    } else {
      table.insert(key[..len].to_vec(), round);
    }
    let index: PrefixIndex<_> = table.iter().rev().map(|(k, &v)| (k, v)).collect();
    let row_li: Vec<_> = table.iter().collect();
    for _ in 0..1000 {
      let key = sample();
      let expected = row_li
        .iter()
        .filter(|(k, _)| key.starts_with(k))
        .map(|&(k, v)| (k.len(), v));
      assert!(
        index.matching(&key).eq(expected),
        "round {round}, key {key:?}"
      );
    }
  }
}
