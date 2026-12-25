//! Contiguous byte-arena ordered key-value B-tree with leaf prefix compression
//! and zero-copy bidirectional range iterators.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod error;

use alloc::{vec, vec::Vec};
use core::{fmt, iter::FusedIterator, mem::size_of};

pub use error::ArenaErr;

const LEAF_CAP: usize = 128;
const TOMBSTONE_LEN: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct ArenaEntry {
  key_off: u32,
  key_len: u32,
  val_off: u32,
  val_len: u32,
}

impl ArenaEntry {
  #[inline]
  fn key<'a>(&self, arena: &'a [u8]) -> &'a [u8] {
    let start = self.key_off as usize;
    let end = start + self.key_len as usize;
    &arena[start..end]
  }

  #[inline]
  fn val<'a>(&self, arena: &'a [u8]) -> Option<&'a [u8]> {
    if self.val_len == TOMBSTONE_LEN {
      return None;
    }
    let start = self.val_off as usize;
    let end = start + self.val_len as usize;
    Some(&arena[start..end])
  }
}

#[derive(Clone)]
struct Leaf {
  prefix_len: u16,
  entries: Vec<ArenaEntry>,
}

impl Leaf {
  #[inline]
  fn first_key<'a>(&self, arena: &'a [u8]) -> &'a [u8] {
    self.entries[0].key(arena)
  }

  fn refresh_prefix(&mut self, arena: &[u8]) {
    if self.entries.len() < 2 {
      self.prefix_len = 0;
      return;
    }
    let first = self.entries[0].key(arena);
    let last = self.entries[self.entries.len() - 1].key(arena);
    let lcp = common_prefix_len(first, last).min(u16::MAX as usize);
    self.prefix_len = lcp as u16;
  }

  fn search(&self, arena: &[u8], probe: &[u8]) -> Result<usize, usize> {
    let pfx = self.prefix_len as usize;
    if pfx > 0 && !self.entries.is_empty() {
      let first = self.entries[0].key(arena);
      let matched = common_prefix_len(probe, &first[..pfx]);
      if matched < pfx {
        return if probe.get(matched) < first.get(matched) {
          Err(0)
        } else {
          Err(self.entries.len())
        };
      }
    }
    let probe_tail = &probe[pfx..];
    self
      .entries
      .binary_search_by(|entry| entry.key(arena)[pfx..].cmp(probe_tail))
  }
}

#[inline]
fn common_prefix_len(a: &[u8], b: &[u8]) -> usize {
  a.iter().zip(b.iter()).take_while(|(x, y)| x == y).count()
}

#[inline]
fn validate_slice_len(bytes: &[u8]) -> Result<u32, ArenaErr> {
  let len = u32::try_from(bytes.len()).map_err(|_| ArenaErr::SliceTooLarge)?;
  if len == TOMBSTONE_LEN {
    return Err(ArenaErr::SliceTooLarge);
  }
  Ok(len)
}

/// Ordered in-memory KV table backed by one contiguous byte arena and compact B-tree leaves.
///
/// Eliminates per-key and per-value heap allocations as well as per-node destructor walks, reducing
/// short-entry metadata to 16 bytes per entry and releasing the whole table in O(1) arena drops.
#[derive(Clone, Default)]
pub struct ArenaBTree {
  arena: Vec<u8>,
  leaves: Vec<Leaf>,
  len: usize,
}

impl fmt::Debug for ArenaBTree {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("ArenaBTree")
      .field("len", &self.len)
      .field("arena_bytes", &self.arena.len())
      .field("leaf_count", &self.leaves.len())
      .finish()
  }
}

impl ArenaBTree {
  /// Creates an empty arena-backed B-tree table.
  pub fn new() -> Self {
    Self::default()
  }

  /// Creates an empty arena-backed B-tree table preallocating `arena_bytes` in the byte arena.
  pub fn with_capacity(arena_bytes: usize) -> Self {
    Self {
      arena: Vec::with_capacity(arena_bytes),
      leaves: Vec::new(),
      len: 0,
    }
  }

  /// Returns the number of distinct keys stored in the table (including tombstones).
  #[inline]
  pub fn len(&self) -> usize {
    self.len
  }

  /// Returns `true` when zero distinct keys are present.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.len == 0
  }

  /// Returns exact allocated heap bytes across the contiguous arena and leaf index arrays.
  pub fn memory_bytes(&self) -> usize {
    let entries_cap: usize = self
      .leaves
      .iter()
      .map(|leaf| leaf.entries.capacity() * size_of::<ArenaEntry>())
      .sum();
    self.arena.capacity() + self.leaves.capacity() * size_of::<Leaf>() + entries_cap
  }

  /// Point lookup borrowing the value slice directly from the arena without allocation.
  ///
  /// Returns `None` if `key` is absent, `Some(None)` if `key` holds a tombstone, or
  /// `Some(Some(val))` for a live value.
  pub fn get(&self, key: &[u8]) -> Option<Option<&[u8]>> {
    if self.leaves.is_empty() {
      return None;
    }
    let leaf_idx = self.locate_leaf(key);
    let leaf = &self.leaves[leaf_idx];
    let slot_idx = leaf.search(&self.arena, key).ok()?;
    Some(leaf.entries[slot_idx].val(&self.arena))
  }

  /// Inserts or overwrites `key` with `Some(val)` or a tombstone (`None`).
  ///
  /// When overwriting an existing live value with a slice no longer than the previous slot,
  /// the bytes are written in place without growing the arena.
  pub fn try_insert(&mut self, key: &[u8], val: Option<&[u8]>) -> Result<(), ArenaErr> {
    if self.leaves.is_empty() {
      let entry = self.alloc_entry(key, val)?;
      self.leaves.push(Leaf {
        prefix_len: 0,
        entries: vec![entry],
      });
      self.len = 1;
      return Ok(());
    }

    let leaf_idx = self.locate_leaf(key);
    match self.leaves[leaf_idx].search(&self.arena, key) {
      Ok(slot_idx) => {
        let cur = self.leaves[leaf_idx].entries[slot_idx];
        let (val_off, val_len) = self.update_val_slot(cur, val)?;
        let slot = &mut self.leaves[leaf_idx].entries[slot_idx];
        slot.val_off = val_off;
        slot.val_len = val_len;
      }
      Err(ins_idx) => {
        let entry = self.alloc_entry(key, val)?;
        let leaf = &mut self.leaves[leaf_idx];
        leaf.entries.insert(ins_idx, entry);
        self.len += 1;
        if leaf.entries.len() > LEAF_CAP {
          let right_entries = leaf.entries.split_off(LEAF_CAP / 2);
          leaf.refresh_prefix(&self.arena);
          let mut right = Leaf {
            prefix_len: 0,
            entries: right_entries,
          };
          right.refresh_prefix(&self.arena);
          self.leaves.insert(leaf_idx + 1, right);
        } else {
          leaf.refresh_prefix(&self.arena);
        }
      }
    }
    Ok(())
  }

  /// Forward ordered zero-copy iterator across all stored entries.
  pub fn iter(&self) -> ArenaRangeIter<'_> {
    self.range_iter(&[], &[], false)
  }

  /// Zero-copy bidirectional range iterator over `[start, end)` (empty `end` means unbounded).
  pub fn range_iter<'a>(
    &'a self,
    start: &'a [u8],
    end: &'a [u8],
    reverse: bool,
  ) -> ArenaRangeIter<'a> {
    if self.leaves.is_empty() || (!end.is_empty() && start >= end) {
      return ArenaRangeIter {
        table: self,
        pos: None,
        start,
        end,
        reverse,
      };
    }

    if reverse {
      let pos = if end.is_empty() {
        let last_leaf = self.leaves.len() - 1;
        let last_slot = self.leaves[last_leaf].entries.len() - 1;
        Some((last_leaf, last_slot))
      } else {
        match self.find_ge(end) {
          Some(ge) => self.step_prev(ge.0, ge.1),
          None => {
            let last_leaf = self.leaves.len() - 1;
            let last_slot = self.leaves[last_leaf].entries.len() - 1;
            Some((last_leaf, last_slot))
          }
        }
      };
      let valid_pos = pos.filter(|&(li, si)| self.leaves[li].entries[si].key(&self.arena) >= start);
      ArenaRangeIter {
        table: self,
        pos: valid_pos,
        start,
        end,
        reverse: true,
      }
    } else {
      let pos = self
        .find_ge(start)
        .filter(|&(li, si)| end.is_empty() || self.leaves[li].entries[si].key(&self.arena) < end);
      ArenaRangeIter {
        table: self,
        pos,
        start,
        end,
        reverse: false,
      }
    }
  }

  #[inline]
  fn locate_leaf(&self, key: &[u8]) -> usize {
    let part = self
      .leaves
      .partition_point(|leaf| leaf.first_key(&self.arena) <= key);
    part.saturating_sub(1)
  }

  fn find_ge(&self, key: &[u8]) -> Option<(usize, usize)> {
    if self.leaves.is_empty() {
      return None;
    }
    let leaf_idx = self.locate_leaf(key);
    let slot_idx = match self.leaves[leaf_idx].search(&self.arena, key) {
      Ok(idx) | Err(idx) => idx,
    };
    if slot_idx < self.leaves[leaf_idx].entries.len() {
      Some((leaf_idx, slot_idx))
    } else if leaf_idx + 1 < self.leaves.len() {
      Some((leaf_idx + 1, 0))
    } else {
      None
    }
  }

  fn step_next(&self, leaf_idx: usize, slot_idx: usize) -> Option<(usize, usize)> {
    if slot_idx + 1 < self.leaves[leaf_idx].entries.len() {
      Some((leaf_idx, slot_idx + 1))
    } else if leaf_idx + 1 < self.leaves.len() {
      Some((leaf_idx + 1, 0))
    } else {
      None
    }
  }

  fn step_prev(&self, leaf_idx: usize, slot_idx: usize) -> Option<(usize, usize)> {
    if slot_idx > 0 {
      Some((leaf_idx, slot_idx - 1))
    } else if leaf_idx > 0 {
      Some((leaf_idx - 1, self.leaves[leaf_idx - 1].entries.len() - 1))
    } else {
      None
    }
  }

  fn ensure_arena_room(&self, extra: usize) -> Result<u32, ArenaErr> {
    let off = u32::try_from(self.arena.len()).map_err(|_| ArenaErr::OffsetOverflow)?;
    let end = self
      .arena
      .len()
      .checked_add(extra)
      .ok_or(ArenaErr::OffsetOverflow)?;
    if end > u32::MAX as usize {
      return Err(ArenaErr::OffsetOverflow);
    }
    Ok(off)
  }

  fn push_checked(&mut self, bytes: &[u8]) -> u32 {
    let off = self.arena.len() as u32;
    self.arena.extend_from_slice(bytes);
    off
  }

  fn alloc_entry(&mut self, key: &[u8], val: Option<&[u8]>) -> Result<ArenaEntry, ArenaErr> {
    let key_len = validate_slice_len(key)?;
    let val_len_checked = match val {
      Some(v) => Some(validate_slice_len(v)?),
      None => None,
    };
    let extra = key.len().saturating_add(val.map_or(0, <[u8]>::len));
    self.ensure_arena_room(extra)?;

    let key_off = self.push_checked(key);
    let (val_off, val_len) = match (val, val_len_checked) {
      (Some(v), Some(vlen)) => (self.push_checked(v), vlen),
      _ => (0, TOMBSTONE_LEN),
    };
    Ok(ArenaEntry {
      key_off,
      key_len,
      val_off,
      val_len,
    })
  }

  fn update_val_slot(
    &mut self,
    cur: ArenaEntry,
    val: Option<&[u8]>,
  ) -> Result<(u32, u32), ArenaErr> {
    match val {
      None => Ok((0, TOMBSTONE_LEN)),
      Some(v) => {
        let vlen = validate_slice_len(v)?;
        if cur.val_len != TOMBSTONE_LEN && v.len() <= cur.val_len as usize {
          let start = cur.val_off as usize;
          self.arena[start..start + v.len()].copy_from_slice(v);
          Ok((cur.val_off, vlen))
        } else {
          self.ensure_arena_room(v.len())?;
          let val_off = self.push_checked(v);
          Ok((val_off, vlen))
        }
      }
    }
  }
}

/// Zero-copy bidirectional cursor over an [`ArenaBTree`].
pub struct ArenaRangeIter<'a> {
  table: &'a ArenaBTree,
  pos: Option<(usize, usize)>,
  start: &'a [u8],
  end: &'a [u8],
  reverse: bool,
}

impl fmt::Debug for ArenaRangeIter<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("ArenaRangeIter")
      .field("pos", &self.pos)
      .field("reverse", &self.reverse)
      .finish()
  }
}

impl<'a> Iterator for ArenaRangeIter<'a> {
  type Item = (&'a [u8], Option<&'a [u8]>);

  fn next(&mut self) -> Option<Self::Item> {
    let (li, si) = self.pos?;
    let entry = self.table.leaves[li].entries[si];
    let k = entry.key(&self.table.arena);
    let v = entry.val(&self.table.arena);

    if self.reverse {
      self.pos = self.table.step_prev(li, si).filter(|&(nli, nsi)| {
        self.table.leaves[nli].entries[nsi].key(&self.table.arena) >= self.start
      });
    } else {
      self.pos = self.table.step_next(li, si).filter(|&(nli, nsi)| {
        self.end.is_empty() || self.table.leaves[nli].entries[nsi].key(&self.table.arena) < self.end
      });
    }

    Some((k, v))
  }
}

impl FusedIterator for ArenaRangeIter<'_> {}
