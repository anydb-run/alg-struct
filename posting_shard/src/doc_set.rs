//! Bucketed 64-bit document identifier sets backed by per-shard `RoaringBitmap`s.

use core::ops::BitOrAssign;
use std::collections::{BTreeMap, btree_map};

use roaring::RoaringBitmap;

use crate::error::ShardErr;

/// Set of 64-bit document identifiers partitioned into `2^CHUNK_BITS`-sized shards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShardedDocSet<const CHUNK_BITS: u32 = 16> {
  chunk_li: BTreeMap<u64, RoaringBitmap>,
}

impl<const CHUNK_BITS: u32> Default for ShardedDocSet<CHUNK_BITS> {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl<const CHUNK_BITS: u32> ShardedDocSet<CHUNK_BITS> {
  /// Number of document identifiers addressable within a single shard.
  pub const SHARD_DOC_CNT: u64 = {
    assert!(
      CHUNK_BITS >= 1 && CHUNK_BITS <= 32,
      "CHUNK_BITS must be in 1..=32 so offsets fit in u32"
    );
    1_u64 << CHUNK_BITS
  };

  /// Inclusive maximum shard-local offset (`SHARD_DOC_CNT - 1`).
  pub const MAX_OFFSET: u64 = Self::SHARD_DOC_CNT - 1;

  /// Creates an empty sharded document set.
  #[inline]
  pub fn new() -> Self {
    let _ = Self::SHARD_DOC_CNT;
    Self {
      chunk_li: BTreeMap::new(),
    }
  }

  #[inline]
  const fn split(doc_id: u64) -> (u64, u32) {
    (doc_id >> CHUNK_BITS, (doc_id & Self::MAX_OFFSET) as u32)
  }

  /// Inserts `doc_id` into its corresponding shard.
  pub fn insert(&mut self, doc_id: u64) {
    let (chunk, offset) = Self::split(doc_id);
    self.chunk_li.entry(chunk).or_default().insert(offset);
  }

  /// Removes `doc_id`, returning `true` if it was present and pruning empty shards.
  pub fn remove(&mut self, doc_id: u64) -> bool {
    let (chunk, offset) = Self::split(doc_id);
    let Some(bitmap) = self.chunk_li.get_mut(&chunk) else {
      return false;
    };
    let removed = bitmap.remove(offset);
    if bitmap.is_empty() {
      self.chunk_li.remove(&chunk);
    }
    removed
  }

  /// Returns `true` if `doc_id` is in the set.
  pub fn contains(&self, doc_id: u64) -> bool {
    let (chunk, offset) = Self::split(doc_id);
    self
      .chunk_li
      .get(&chunk)
      .is_some_and(|bitmap| bitmap.contains(offset))
  }

  /// Total number of document identifiers across all shards.
  pub fn len(&self) -> u64 {
    self.chunk_li.values().map(RoaringBitmap::len).sum()
  }

  /// Number of populated shards.
  #[inline]
  pub fn chunk_cnt(&self) -> usize {
    self.chunk_li.len()
  }

  /// Returns `true` if the set contains no document identifiers.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.chunk_li.is_empty()
  }

  /// Iterates all document identifiers in ascending order.
  pub fn iter(&self) -> impl Iterator<Item = u64> + '_ {
    self.chunk_li.iter().flat_map(|(chunk, bitmap)| {
      bitmap
        .iter()
        .map(move |offset| (chunk << CHUNK_BITS) | u64::from(offset))
    })
  }

  /// Intersects `self` with `other` in place, shard by shard.
  pub fn and_assign(&mut self, other: &Self) {
    self
      .chunk_li
      .retain(|chunk, bitmap| match other.chunk_li.get(chunk) {
        Some(other_bitmap) => {
          *bitmap &= other_bitmap;
          !bitmap.is_empty()
        }
        None => false,
      });
  }

  /// Unions `other` into `self` in place, shard by shard.
  pub fn or_assign(&mut self, other: &Self) {
    for (chunk, bitmap) in &other.chunk_li {
      self
        .chunk_li
        .entry(*chunk)
        .or_default()
        .bitor_assign(bitmap);
    }
  }

  /// Removes every document identifier present in `other` from `self`.
  pub fn difference_assign(&mut self, other: &Self) {
    self
      .chunk_li
      .retain(|chunk, bitmap| match other.chunk_li.get(chunk) {
        Some(other_bitmap) => {
          *bitmap -= other_bitmap;
          !bitmap.is_empty()
        }
        None => true,
      });
  }

  /// Builds the dense universe set `0..=max_doc_id`.
  pub fn universe(max_doc_id: u64) -> Self {
    let mut out = Self::new();
    let (last_chunk, last_off) = Self::split(max_doc_id);
    let full_last = Self::MAX_OFFSET as u32;
    for chunk in 0..=last_chunk {
      let last = if chunk == last_chunk {
        last_off
      } else {
        full_last
      };
      let mut bitmap = RoaringBitmap::new();
      bitmap.insert_range(0..=last);
      if !bitmap.is_empty() {
        out.chunk_li.insert(chunk, bitmap);
      }
    }
    out
  }

  /// Returns `true` if `chunk` has a populated shard bitmap.
  #[inline]
  pub fn contains_chunk(&self, chunk: u64) -> bool {
    self.chunk_li.contains_key(&chunk)
  }

  /// Returns a shared reference to the bitmap stored for `chunk`, if present.
  #[inline]
  pub fn chunk(&self, chunk: u64) -> Option<&RoaringBitmap> {
    self.chunk_li.get(&chunk)
  }

  /// Unions a shard-local `bitmap` into `chunk`, ignoring empty inputs and
  /// rejecting offsets greater than [`Self::MAX_OFFSET`].
  pub fn union_chunk(&mut self, chunk: u64, bitmap: RoaringBitmap) -> Result<(), ShardErr> {
    if let Some(max_off) = bitmap.max().map(u64::from)
      && max_off > Self::MAX_OFFSET
    {
      return Err(ShardErr::OffsetOutOfRange {
        offset: max_off,
        max_offset: Self::MAX_OFFSET,
      });
    }
    if bitmap.is_empty() {
      return Ok(());
    }
    match self.chunk_li.entry(chunk) {
      btree_map::Entry::Vacant(entry) => {
        entry.insert(bitmap);
      }
      btree_map::Entry::Occupied(mut entry) => *entry.get_mut() |= bitmap,
    }
    Ok(())
  }

  /// Iterates `(chunk_id, bitmap)` pairs in ascending shard order.
  #[inline]
  pub fn chunks(&self) -> btree_map::Iter<'_, u64, RoaringBitmap> {
    self.chunk_li.iter()
  }

  /// Iterates mutable `(chunk_id, bitmap)` pairs in ascending shard order.
  #[inline]
  pub fn chunks_mut(&mut self) -> btree_map::IterMut<'_, u64, RoaringBitmap> {
    self.chunk_li.iter_mut()
  }

  /// Retains only the shards satisfying predicate `f`.
  #[inline]
  pub fn retain_chunks(&mut self, f: impl FnMut(&u64, &mut RoaringBitmap) -> bool) {
    self.chunk_li.retain(f);
  }
}
