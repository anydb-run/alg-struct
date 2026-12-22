//! Immutable path-compressed radix tree for arbitrary byte prefixes.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::{vec, vec::Vec};
use core::{iter::from_fn, ops::Range};

#[derive(Clone, Debug)]
struct Node<T> {
  label: Range<usize>,
  child: Range<usize>,
  value: Option<T>,
}

/// A flat snapshot. Collecting duplicate prefixes keeps the last value.
/// Group subscribers sharing a prefix before building the snapshot.
#[derive(Clone, Debug)]
pub struct PrefixIndex<T> {
  byte_li: Vec<u8>,
  node_li: Vec<Node<T>>,
}

impl<K: AsRef<[u8]>, T> FromIterator<(K, T)> for PrefixIndex<T> {
  fn from_iter<I: IntoIterator<Item = (K, T)>>(iter: I) -> Self {
    let mut row_li: Vec<_> = iter
      .into_iter()
      .map(|(key, value)| (key, Some(value)))
      .collect();
    row_li.sort_by(|a, b| a.0.as_ref().cmp(b.0.as_ref()));
    let mut byte_li = Vec::new();
    let mut node_li = vec![Node {
      label: 0..0,
      child: 0..0,
      value: None,
    }];
    // Each work item consumes one sorted interval. Siblings stay contiguous.
    let mut work = vec![(0, 0, 0..row_li.len())];
    while let Some((id, depth, range)) = work.pop() {
      let mut start = range.start;
      while start < range.end && row_li[start].0.as_ref().len() == depth {
        node_li[id].value = row_li[start].1.take();
        start += 1;
      }
      let first_child = node_li.len();
      while start < range.end {
        let first = row_li[start].0.as_ref();
        let mut end = start + 1;
        while end < range.end && row_li[end].0.as_ref()[depth] == first[depth] {
          end += 1;
        }
        let offset = byte_li.len();
        let value = if end == start + 1 {
          // A singleton is already a leaf, even when its suffix is long.
          byte_li.extend_from_slice(&first[depth..]);
          row_li[start].1.take()
        } else {
          // In lexicographic order the extremes bound the common prefix.
          let last = row_li[end - 1].0.as_ref();
          let shared = depth
            + 1
            + first[depth + 1..]
              .iter()
              .zip(&last[depth + 1..])
              .take_while(|(a, b)| a == b)
              .count();
          byte_li.extend_from_slice(&first[depth..shared]);
          work.push((node_li.len(), shared, start..end));
          None
        };
        node_li.push(Node {
          label: offset..byte_li.len(),
          child: 0..0,
          value,
        });
        start = end;
      }
      node_li[id].child = first_child..node_li.len();
    }
    Self { byte_li, node_li }
  }
}

impl<T> PrefixIndex<T> {
  /// Yields matching prefix lengths and values, shortest first, without allocation.
  /// An empty prefix matches every key, including an empty key.
  pub fn matching(&self, key: &[u8]) -> impl Iterator<Item = (usize, &T)> {
    const ALPHABET: usize = 1 << u8::BITS;
    let mut next = self.node_li.first();
    let mut rest = key;
    from_fn(move || {
      loop {
        let node = next.take()?;
        let len = key.len() - rest.len();
        next = rest.first().and_then(|head| {
          let child = &self.node_li[node.child.clone()];
          let found = match child {
            [] => return None,
            [only] => only,
            // Sorted, distinct leading bytes cover the entire alphabet here.
            _ if child.len() == ALPHABET => &child[usize::from(*head)],
            _ => {
              let idx = child
                .binary_search_by_key(head, |n| self.byte_li[n.label.start])
                .ok()?;
              &child[idx]
            }
          };
          rest = rest.strip_prefix(&self.byte_li[found.label.clone()])?;
          Some(found)
        });
        if let Some(value) = &node.value {
          return Some((len, value));
        }
      }
    })
  }
}
