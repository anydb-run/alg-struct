//! Zero-copy borrowed view over an owned `PtrMph` or serialized wire bytes.

use eliasfano::EliasFanoRef;
use ihash::hash64;

use crate::{
  codec::validate_and_parse,
  error::Error,
  hash::{BucketFn, mix64, slot_of},
  simd,
};

/// Zero-copy borrowed view over a serialized or owned PtrHash table.
#[derive(Clone, Copy)]
pub struct PtrMphRef<'a> {
  pub(crate) len: usize,
  pub(crate) slot_count: u64,
  pub(crate) seed: u64,
  pub(crate) bucket_fn: BucketFn,
  pub(crate) pilot_li: &'a [u8],
  pub(crate) remap: EliasFanoRef<'a>,
}

impl<'a> PtrMphRef<'a> {
  /// Strictly validates and borrows a view directly over serialized wire bytes.
  pub fn from_bytes(buf: &'a [u8]) -> Result<Self, Error> {
    let parsed = validate_and_parse(buf)?;
    Ok(Self {
      len: parsed.len,
      slot_count: parsed.slot_count as u64,
      seed: parsed.seed,
      bucket_fn: BucketFn::new(parsed.bucket_count as u64),
      pilot_li: parsed.pilot_li,
      remap: parsed.remap,
    })
  }

  /// Returns the number of indexed keys.
  #[inline]
  pub fn len(&self) -> usize {
    self.len
  }

  /// Returns `true` if the table contains no keys.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.len == 0
  }

  /// Maps a pre-hashed 64-bit key to its slot index in `0..len` (or `0` when empty).
  #[inline]
  pub fn index_hash(&self, hash: u64) -> usize {
    if self.len <= 1 {
      return 0;
    }
    let h = mix64(hash ^ self.seed);
    let bucket = self.bucket_fn.bucket(h);
    let pilot = self.pilot_li[bucket];
    let slot = slot_of(h, pilot, self.slot_count);
    self.remap_slot(slot)
  }

  /// Hashes `key` with `ihash::hash64` and maps it to its slot index in `0..len`.
  #[inline]
  pub fn index_key(&self, key: &[u8]) -> usize {
    self.index_hash(hash64(key))
  }

  /// Maps the common prefix of `hash_li` and `out` using SIMD batch mixing.
  pub fn index_batch(&self, hash_li: &[u64], out: &mut [usize]) {
    let count = hash_li.len().min(out.len());
    if self.len <= 1 {
      out[..count].fill(0);
      return;
    }

    let (hash_chunk_li, hash_rem) = hash_li[..count].as_chunks::<4>();
    let (out_chunk_li, out_rem) = out[..count].as_chunks_mut::<4>();

    if !hash_chunk_li.is_empty() {
      simd::index_batch_chunks(self, hash_chunk_li, out_chunk_li);
    }

    for (&hash, dst) in hash_rem.iter().zip(out_rem.iter_mut()) {
      *dst = self.index_hash(hash);
    }
  }

  /// Scalar reference implementation of [`Self::index_batch`] for parity checks and benchmarks.
  #[doc(hidden)]
  pub fn index_batch_scalar(&self, hash_li: &[u64], out: &mut [usize]) {
    let count = hash_li.len().min(out.len());
    for (&hash, dst) in hash_li[..count].iter().zip(out[..count].iter_mut()) {
      *dst = self.index_hash(hash);
    }
  }

  #[inline(always)]
  pub(crate) fn remap_slot(&self, slot: usize) -> usize {
    if slot < self.len {
      slot
    } else {
      // `validate_and_parse` enforces every `remap` entry is strictly `< self.len`.
      // Trailing unused overflow slots beyond `remap.len()` map safely to slot `0`.
      self
        .remap
        .get(slot - self.len)
        .map_or(0, |idx| idx as usize)
    }
  }
}

impl core::fmt::Debug for PtrMphRef<'_> {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.debug_struct("PtrMphRef")
      .field("len", &self.len)
      .field("slot_count", &self.slot_count)
      .field("bucket_count", &self.pilot_li.len())
      .finish()
  }
}
