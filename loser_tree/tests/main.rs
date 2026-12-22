use core::cmp::Ordering;

use loser_tree::LoserTree;

struct Rng(u64);

impl Rng {
  fn next_u64(&mut self) -> u64 {
    let mut x = self.0;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    self.0 = x;
    x
  }
}

#[test]
fn empty_and_single_stream() {
  let mut empty: LoserTree<u32, _> = LoserTree::with_ord(vec![]);
  assert!(empty.is_empty());
  assert_eq!(empty.stream_len(), 0);
  assert_eq!(empty.peek_winner(), None);
  assert_eq!(empty.pop_winner(), None);

  let none_only: LoserTree<u32, _> = LoserTree::with_ord(vec![None, None, None]);
  assert!(none_only.is_empty());

  let mut iter = [2u32, 5, 9].into_iter();
  let mut single = LoserTree::with_ord(vec![iter.next()]);
  let mut out = Vec::new();
  while let Some((idx, _)) = single.peek_winner() {
    assert_eq!(idx, 0);
    out.push(single.replace_winner(iter.next()).unwrap().1);
  }
  assert_eq!(out, vec![2, 5, 9]);
}

#[test]
fn k_way_merge_matches_sort_and_is_stable() {
  let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
  for k in [2usize, 3, 5, 7, 16, 17, 33, 64] {
    let mut runs: Vec<Vec<u64>> = (0..k)
      .map(|_| {
        let len = (rng.next_u64() as usize) % 25;
        let mut r: Vec<u64> = (0..len).map(|_| rng.next_u64() % 12).collect();
        r.sort_unstable();
        r
      })
      .collect();

    let mut expected: Vec<(u64, usize)> = runs
      .iter()
      .enumerate()
      .flat_map(|(idx, r)| r.iter().map(move |&v| (v, idx)))
      .collect();
    expected.sort();

    let mut iters: Vec<_> = runs.iter_mut().map(|r| r.iter().copied()).collect();
    let heads = iters.iter_mut().map(|it| it.next()).collect();
    let mut tree = LoserTree::with_ord(heads);

    let mut actual = Vec::new();
    while let Some((idx, _)) = tree.peek_winner() {
      let next = iters[idx].next();
      let (w_idx, val) = tree.replace_winner(next).unwrap();
      actual.push((val, w_idx));
    }
    assert_eq!(actual, expected, "mismatch for k={k}");
  }
}

#[test]
fn custom_descending_comparator() {
  let mut runs = [vec![9i32, 5, 1].into_iter(), vec![8i32, 5, 2].into_iter()];
  let heads = runs.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::new(heads, |a, b| b.cmp(a).then(Ordering::Equal));
  let mut out = Vec::new();
  while let Some((idx, _)) = tree.peek_winner() {
    let next = runs[idx].next();
    let (w, v) = tree.replace_winner(next).unwrap();
    out.push((v, w));
  }
  assert_eq!(out, vec![(9, 0), (8, 1), (5, 0), (5, 1), (2, 1), (1, 0)]);
}
