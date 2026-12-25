//! SwissTable 16-slot SIMD multi-map with intrusive row chains for SQL hash joins.

use alloc::{vec, vec::Vec};
use core::mem::size_of;

use crate::{
  error::Error,
  simd::{EMPTY_CTRL, h2, match_byte, match_empty},
};

/// Sentinel terminating an intrusive row chain.
pub const CHAIN_END: u32 = u32::MAX;

/// Number of slots per SIMD control group.
const GROUP_WIDTH: usize = 16;

/// Payload stored per occupied slot (`hash` enables exact 64-bit collision rejection).
#[derive(Clone, Copy)]
struct MultiSlot {
  hash: u64,
  head: u32,
}

const EMPTY_SLOT: MultiSlot = MultiSlot {
  hash: 0,
  head: CHAIN_END,
};

/// Open-addressing hash multi-map with 16-slot SIMD control groups and intrusive row chains.
///
/// Tracks occupied distinct-hash slots separately from total row count so heavily
/// skewed duplicate keys stay compact. Uses a 7/8 (87.5%) max load factor and
/// rejects overflow beyond `u32::MAX - 1` rows with [`Error::RowLimitExceeded`].
#[derive(Clone)]
pub struct FlatMultiMap {
  ctrl_li: Vec<[u8; GROUP_WIDTH]>,
  slot_li: Vec<MultiSlot>,
  next_li: Vec<u32>,
  group_mask: usize,
  occupied_cnt: usize,
  growth_left: usize,
}

impl Default for FlatMultiMap {
  fn default() -> Self {
    Self::new(0)
  }
}

impl FlatMultiMap {
  /// Allocates a table sized for approximately `row_hint` distinct build rows.
  pub fn new(row_hint: usize) -> Self {
    let min_slots = row_hint.saturating_mul(8) / 7 + 1;
    let groups = min_slots.div_ceil(GROUP_WIDTH).next_power_of_two().max(1);
    let cap = groups * GROUP_WIDTH;
    Self {
      ctrl_li: vec![[EMPTY_CTRL; GROUP_WIDTH]; groups],
      slot_li: vec![EMPTY_SLOT; cap],
      next_li: Vec::with_capacity(row_hint),
      group_mask: groups - 1,
      occupied_cnt: 0,
      growth_left: (cap * 7) / 8,
    }
  }

  /// Clears all rows and control bytes while retaining backing allocations.
  pub fn clear(&mut self) {
    self.ctrl_li.fill([EMPTY_CTRL; GROUP_WIDTH]);
    self.slot_li.fill(EMPTY_SLOT);
    self.next_li.clear();
    self.occupied_cnt = 0;
    self.growth_left = (self.slot_li.len() * 7) / 8;
  }

  /// Releases all heap allocations immediately. Subsequent pushes re-allocate transparently.
  pub fn release(&mut self) {
    self.ctrl_li = Vec::new();
    self.slot_li = Vec::new();
    self.next_li = Vec::new();
    self.group_mask = 0;
    self.occupied_cnt = 0;
    self.growth_left = 0;
  }

  /// Returns current heap capacity in bytes occupied by control groups, slots, and row links.
  #[inline]
  pub fn heap_bytes(&self) -> usize {
    self.ctrl_li.capacity() * size_of::<[u8; GROUP_WIDTH]>()
      + self.slot_li.capacity() * size_of::<MultiSlot>()
      + self.next_li.capacity() * size_of::<u32>()
  }

  /// Estimates heap capacity in bytes required by [`Self::new`].
  #[inline]
  pub fn estimate_heap_bytes(row_hint: usize) -> usize {
    let min_slots = row_hint.saturating_mul(8) / 7 + 1;
    let groups = min_slots.div_ceil(GROUP_WIDTH).next_power_of_two().max(1);
    let cap = groups * GROUP_WIDTH;
    groups * size_of::<[u8; GROUP_WIDTH]>()
      + cap * size_of::<MultiSlot>()
      + row_hint * size_of::<u32>()
  }

  /// Total number of build rows appended (including `None` null-key rows).
  #[inline]
  pub fn len(&self) -> usize {
    self.next_li.len()
  }

  /// Returns `true` when no build rows have been appended.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.next_li.is_empty()
  }

  /// Number of distinct 64-bit hashes stored in the slot array.
  #[inline]
  pub fn distinct_len(&self) -> usize {
    self.occupied_cnt
  }

  /// Appends a batch of build row hashes, linking duplicates via head insertion.
  pub fn push_many(&mut self, hash_li: &[Option<u64>]) -> Result<(), Error> {
    if self.slot_li.is_empty() && !hash_li.is_empty() {
      *self = Self::new(hash_li.len());
    }
    self.next_li.reserve(hash_li.len());
    for opt_hash in hash_li {
      let row_u32 = u32::try_from(self.next_li.len()).map_err(|_| Error::RowLimitExceeded)?;
      if row_u32 == CHAIN_END {
        return Err(Error::RowLimitExceeded);
      }
      let Some(hash) = *opt_hash else {
        self.next_li.push(CHAIN_END);
        continue;
      };
      self.insert_row(hash, row_u32);
    }
    Ok(())
  }

  /// Inserts one `(hash, row_id)` pair into the table.
  #[inline]
  fn insert_row(&mut self, hash: u64, row_id: u32) {
    let tag = h2(hash);
    loop {
      let mut g = (hash as usize) & self.group_mask;
      loop {
        let base = g * GROUP_WIDTH;
        let ctrl_group = &self.ctrl_li[g];
        let mut match_mask = match_byte(ctrl_group, tag);
        while match_mask != 0 {
          let lane = match_mask.trailing_zeros() as usize;
          match_mask &= match_mask - 1;
          let idx = base + lane;
          if self.slot_li[idx].hash == hash {
            self.next_li.push(self.slot_li[idx].head);
            self.slot_li[idx].head = row_id;
            return;
          }
        }
        let empty_mask = match_empty(ctrl_group);
        if empty_mask != 0 {
          if self.growth_left == 0 {
            self.grow();
            break;
          }
          let lane = empty_mask.trailing_zeros() as usize;
          let idx = base + lane;
          self.ctrl_li[g][lane] = tag;
          self.slot_li[idx] = MultiSlot { hash, head: row_id };
          self.next_li.push(CHAIN_END);
          self.occupied_cnt += 1;
          self.growth_left -= 1;
          return;
        }
        g = (g + 1) & self.group_mask;
      }
    }
  }

  /// Returns the head row index matching `hash`, or `None` when absent.
  #[inline]
  pub fn lookup(&self, hash: u64) -> Option<u32> {
    if self.slot_li.is_empty() {
      return None;
    }
    let tag = h2(hash);
    let mut g = (hash as usize) & self.group_mask;
    loop {
      let base = g * GROUP_WIDTH;
      let ctrl_group = &self.ctrl_li[g];
      let mut match_mask = match_byte(ctrl_group, tag);
      while match_mask != 0 {
        let lane = match_mask.trailing_zeros() as usize;
        match_mask &= match_mask - 1;
        let idx = base + lane;
        if self.slot_li[idx].hash == hash {
          return Some(self.slot_li[idx].head);
        }
      }
      if match_empty(ctrl_group) != 0 {
        return None;
      }
      g = (g + 1) & self.group_mask;
    }
  }

  /// Iterates over every row index chained under `hash`.
  #[inline]
  pub fn probe(&self, hash: u64) -> ChainIter<'_> {
    self.chain_from(self.lookup(hash).unwrap_or(CHAIN_END))
  }

  /// Resumes iterating a row chain starting from `head` (or empty when `CHAIN_END`).
  #[inline]
  pub fn chain_from(&self, head: u32) -> ChainIter<'_> {
    ChainIter {
      next_li: &self.next_li,
      cur: if (head as usize) < self.next_li.len() {
        head
      } else {
        CHAIN_END
      },
    }
  }

  /// Returns a detached cross-batch cursor positioned at the first matching row for `hash`.
  #[inline]
  pub fn chain_cursor(&self, hash: u64) -> ChainCursor {
    ChainCursor::from_head(self.lookup(hash))
  }

  /// Advances a single row link without holding an immutable borrow across batches.
  #[inline]
  pub fn next_row(&self, row_id: u32) -> Option<u32> {
    self
      .next_li
      .get(row_id as usize)
      .copied()
      .filter(|&next| next != CHAIN_END)
  }

  /// Resolves the head row index for the common prefix of `hash_li` and `out`.
  pub fn probe_batch(&self, hash_li: &[u64], out: &mut [Option<u32>]) {
    let n = hash_li.len().min(out.len());
    for (&hash, dst) in hash_li[..n].iter().zip(out[..n].iter_mut()) {
      *dst = self.lookup(hash);
    }
  }

  fn grow(&mut self) {
    let new_groups = ((self.group_mask + 1) * 2).max(1);
    let new_cap = new_groups * GROUP_WIDTH;
    let new_mask = new_groups - 1;
    let mut new_ctrl = vec![[EMPTY_CTRL; GROUP_WIDTH]; new_groups];
    let mut new_slots = vec![EMPTY_SLOT; new_cap];

    for (g_idx, ctrl_group) in self.ctrl_li.iter().enumerate() {
      let src_base = g_idx * GROUP_WIDTH;
      for (lane_idx, &ctrl) in ctrl_group.iter().enumerate() {
        if ctrl == EMPTY_CTRL {
          continue;
        }
        let slot = self.slot_li[src_base + lane_idx];
        let mut g = (slot.hash as usize) & new_mask;
        loop {
          let base = g * GROUP_WIDTH;
          let empty_mask = match_empty(&new_ctrl[g]);
          if empty_mask != 0 {
            let lane = empty_mask.trailing_zeros() as usize;
            new_ctrl[g][lane] = ctrl;
            new_slots[base + lane] = slot;
            break;
          }
          g = (g + 1) & new_mask;
        }
      }
    }

    self.ctrl_li = new_ctrl;
    self.slot_li = new_slots;
    self.group_mask = new_mask;
    self.growth_left = (new_cap * 7) / 8 - self.occupied_cnt;
  }
}

/// Iterator walking one intrusive build-row chain.
pub struct ChainIter<'a> {
  next_li: &'a [u32],
  cur: u32,
}

impl Iterator for ChainIter<'_> {
  type Item = u32;

  #[inline]
  fn next(&mut self) -> Option<Self::Item> {
    if self.cur == CHAIN_END {
      return None;
    }
    let row = self.cur;
    self.cur = self.next_li[row as usize];
    Some(row)
  }
}

/// Lifetime-free cursor for resuming intrusive row-chain scans across output batches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainCursor {
  cur: u32,
}

impl ChainCursor {
  /// Returns an exhausted cursor.
  #[inline]
  pub const fn empty() -> Self {
    Self { cur: CHAIN_END }
  }

  /// Constructs a cursor from an optional head row index returned by [`FlatMultiMap::lookup`].
  #[inline]
  pub const fn from_head(head: Option<u32>) -> Self {
    match head {
      Some(cur) => Self { cur },
      None => Self { cur: CHAIN_END },
    }
  }

  /// Returns `true` when no further rows remain on this chain.
  #[inline]
  pub const fn is_done(&self) -> bool {
    self.cur == CHAIN_END
  }

  /// Peeks the next unread row index without advancing the cursor.
  #[inline]
  pub const fn current(&self) -> Option<u32> {
    if self.cur == CHAIN_END {
      None
    } else {
      Some(self.cur)
    }
  }

  /// Yields the current row index from `map` and advances to its successor.
  #[inline]
  pub fn next_in(&mut self, map: &FlatMultiMap) -> Option<u32> {
    if self.cur == CHAIN_END {
      return None;
    }
    let row = self.cur;
    if row as usize >= map.len() {
      self.cur = CHAIN_END;
      return None;
    }
    self.cur = map.next_row(row).unwrap_or(CHAIN_END);
    Some(row)
  }
}
