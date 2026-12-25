//! Compact `#![no_std]` Elias-Fano codec for non-decreasing `u64` sequences.

#![no_std]

extern crate alloc;

mod codec;
mod error;
mod simd;
mod view;

use alloc::{vec, vec::Vec};

use codec::{
  HEADER_LEN, SELECT_STRIDE, Words, calc_low_bit, encode_header, low_mask, lower_word_count,
  pack_lower, safe_shr, select_sample_count, validate_and_parse,
};
pub use error::Error;
pub use view::{EliasFanoRef, Iter};

const ENCODE_BATCH: usize = 64;

/// Owned Elias-Fano succinct representation of a non-decreasing `u64` sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EliasFano {
  len: usize,
  low_bit: u8,
  lower: Vec<u64>,
  upper: Vec<u64>,
  select_index: Vec<u64>,
}

impl EliasFano {
  /// Encodes a non-decreasing sequence using `fearless_simd` batch splitting.
  pub fn from_sorted(val_li: &[u64]) -> Result<Self, Error> {
    Self::build::<true>(val_li)
  }

  /// Encodes a non-decreasing `u32` sequence without failing, clamping any non-monotonic drop.
  pub fn from_monotone_u32(val_li: &[u32]) -> Self {
    if val_li.is_empty() {
      return Self {
        len: 0,
        low_bit: 0,
        lower: Vec::new(),
        upper: Vec::new(),
        select_index: Vec::new(),
      };
    }

    let len = val_li.len();
    let max_val = val_li.iter().copied().max().unwrap_or(0) as u64;
    let low_bit = calc_low_bit(max_val, len);
    let mask = low_mask(low_bit);
    let max_high = safe_shr(max_val, low_bit);

    let lower_bits = (len as u64).saturating_mul(low_bit as u64);
    let lower_words = lower_bits.div_ceil(64) as usize;
    let upper_bits = len.saturating_add(max_high as usize);
    let upper_words = upper_bits.div_ceil(64);
    let select_len = select_sample_count(len);

    let mut lower = vec![0u64; lower_words];
    let mut upper = vec![0u64; upper_words];
    let mut select_index = vec![0u64; select_len];

    let mut bit_pos = 0usize;
    let mut prev = 0u64;
    let low_bit_usize = low_bit as usize;
    for (idx, &raw) in val_li.iter().enumerate() {
      let v = (raw as u64).max(prev);
      prev = v;
      pack_lower(&mut lower, &mut bit_pos, v & mask, low_bit_usize);
      let pos = idx + (safe_shr(v, low_bit) as usize);
      upper[pos >> 6] |= 1u64 << (pos & 63);
      if (idx & (SELECT_STRIDE - 1)) == 0 {
        select_index[idx / SELECT_STRIDE] = pos as u64;
      }
    }

    Self {
      len,
      low_bit,
      lower,
      upper,
      select_index,
    }
  }

  /// Scalar reference encoder used for parity checks and benchmarks.
  #[doc(hidden)]
  pub fn from_sorted_scalar(val_li: &[u64]) -> Result<Self, Error> {
    Self::build::<false>(val_li)
  }

  fn build<const USE_SIMD: bool>(val_li: &[u64]) -> Result<Self, Error> {
    if val_li.is_empty() {
      return Ok(Self {
        len: 0,
        low_bit: 0,
        lower: Vec::new(),
        upper: Vec::new(),
        select_index: Vec::new(),
      });
    }

    for pair in val_li.windows(2) {
      if pair[1] < pair[0] {
        return Err(Error::NotSorted);
      }
    }

    let len = val_li.len();
    let max_val = val_li[len - 1];
    let low_bit = calc_low_bit(max_val, len);
    let mask = low_mask(low_bit);
    let max_high = safe_shr(max_val, low_bit);

    let lower_words = lower_word_count(len as u64, low_bit)?;
    let upper_bits = len
      .checked_add(usize::try_from(max_high).map_err(|_| Error::InvalidLayout)?)
      .ok_or(Error::InvalidLayout)?;
    let upper_words = upper_bits.div_ceil(64);
    let select_len = select_sample_count(len);

    let mut lower = vec![0u64; lower_words];
    let mut upper = vec![0u64; upper_words];
    let mut select_index = vec![0u64; select_len];

    let mut lo_buf = [0u64; ENCODE_BATCH];
    let mut hi_buf = [0u64; ENCODE_BATCH];
    let mut bit_pos = 0usize;
    let mut idx = 0usize;
    let use_u32 = max_val <= (u32::MAX as u64) && low_bit < 32;
    let low_bit_usize = low_bit as usize;

    for chunk in val_li.chunks(ENCODE_BATCH) {
      let n = chunk.len();
      let lo_slice = &mut lo_buf[..n];
      let hi_slice = &mut hi_buf[..n];

      if USE_SIMD {
        if use_u32 {
          simd::split_lo_hi_u32(chunk, low_bit, mask as u32, lo_slice, hi_slice);
        } else {
          simd::split_lo_hi_u64(chunk, low_bit, mask, lo_slice, hi_slice);
        }
      } else {
        for ((&v, lo_dst), hi_dst) in chunk
          .iter()
          .zip(lo_slice.iter_mut())
          .zip(hi_slice.iter_mut())
        {
          *lo_dst = v & mask;
          *hi_dst = safe_shr(v, low_bit);
        }
      }

      for j in 0..n {
        pack_lower(&mut lower, &mut bit_pos, lo_slice[j], low_bit_usize);
        let pos = idx + (hi_slice[j] as usize);
        upper[pos >> 6] |= 1u64 << (pos & 63);
        if (idx & (SELECT_STRIDE - 1)) == 0 {
          select_index[idx / SELECT_STRIDE] = pos as u64;
        }
        idx += 1;
      }
    }

    Ok(Self {
      len,
      low_bit,
      lower,
      upper,
      select_index,
    })
  }

  /// Returns the number of encoded elements.
  #[inline]
  pub fn len(&self) -> usize {
    self.len
  }

  /// Returns `true` if the sequence contains no elements.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.len == 0
  }

  /// Returns the largest (last) value, or `None` when empty.
  #[inline]
  pub fn max_val(&self) -> Option<u64> {
    self.as_ref().max_val()
  }

  /// Returns the serialized size in bytes.
  #[inline]
  pub fn bytes(&self) -> usize {
    HEADER_LEN + (self.lower.len() + self.upper.len() + self.select_index.len()) * 8
  }

  /// Returns the amortized space usage in bits per entry.
  #[inline]
  pub fn bits_per_entry(&self) -> f64 {
    if self.len == 0 {
      0.0
    } else {
      (self.bytes() as f64 * 8.0) / (self.len as f64)
    }
  }

  /// Borrows a zero-copy view over this sequence.
  #[inline]
  pub fn as_ref(&self) -> EliasFanoRef<'_> {
    EliasFanoRef {
      len: self.len,
      low_bit: self.low_bit,
      lower: Words::Native(&self.lower),
      upper: Words::Native(&self.upper),
      select_index: Words::Native(&self.select_index),
    }
  }

  /// Returns the value at `idx`, or `None` if out of bounds.
  #[inline]
  pub fn get(&self, idx: usize) -> Option<u64> {
    self.as_ref().get(idx)
  }

  /// Decodes values for the common prefix of `idx_li` and `out` using SIMD batching.
  #[inline]
  pub fn get_batch(&self, idx_li: &[usize], out: &mut [Option<u64>]) {
    self.as_ref().get_batch(idx_li, out);
  }

  /// Scalar reference implementation of [`Self::get_batch`] for parity checks and benchmarks.
  #[doc(hidden)]
  #[inline]
  pub fn get_batch_scalar(&self, idx_li: &[usize], out: &mut [Option<u64>]) {
    self.as_ref().get_batch_scalar(idx_li, out);
  }

  /// Returns the first `(index, value)` whose value is greater than or equal to `target`.
  #[inline]
  pub fn next_geq(&self, target: u64) -> Option<(usize, u64)> {
    self.as_ref().next_geq(target)
  }

  /// Returns a forward iterator over all decoded values in order.
  #[inline]
  pub fn iter(&self) -> Iter<'_> {
    self.as_ref().iter()
  }

  /// Appends the serialized wire representation to `out`.
  pub fn encode_to(&self, out: &mut Vec<u8>) {
    out.reserve(self.bytes());
    encode_header(
      out,
      self.len,
      self.low_bit,
      self.upper.len(),
      self.select_index.len(),
    );
    for &w in &self.lower {
      out.extend_from_slice(&w.to_le_bytes());
    }
    for &w in &self.upper {
      out.extend_from_slice(&w.to_le_bytes());
    }
    for &w in &self.select_index {
      out.extend_from_slice(&w.to_le_bytes());
    }
  }

  /// Serializes this sequence to a new byte vector.
  pub fn to_bytes(&self) -> Vec<u8> {
    let mut out = Vec::with_capacity(self.bytes());
    self.encode_to(&mut out);
    out
  }

  pub(crate) fn from_validated_parts(
    len: usize,
    low_bit: u8,
    lower: Vec<u64>,
    upper: Vec<u64>,
    select_index: Vec<u64>,
  ) -> Self {
    Self {
      len,
      low_bit,
      lower,
      upper,
      select_index,
    }
  }

  /// Strictly validates and decodes an owned sequence from wire bytes.
  pub fn from_bytes(buf: &[u8]) -> Result<Self, Error> {
    let parsed = validate_and_parse(buf)?;
    let lower = parsed
      .lower
      .iter()
      .map(|&b| u64::from_le_bytes(b))
      .collect();
    let upper = parsed
      .upper
      .iter()
      .map(|&b| u64::from_le_bytes(b))
      .collect();
    let select_index = parsed
      .select_index
      .iter()
      .map(|&b| u64::from_le_bytes(b))
      .collect();
    Ok(Self {
      len: parsed.len,
      low_bit: parsed.low_bit,
      lower,
      upper,
      select_index,
    })
  }
}

impl From<EliasFanoRef<'_>> for EliasFano {
  /// Materializes an owned [`EliasFano`] from an already-validated view without re-validating.
  fn from(view: EliasFanoRef<'_>) -> Self {
    let lower = (0..view.lower.len()).map(|i| view.lower.get(i)).collect();
    let upper = (0..view.upper.len()).map(|i| view.upper.get(i)).collect();
    let select_index = (0..view.select_index.len())
      .map(|i| view.select_index.get(i))
      .collect();
    Self::from_validated_parts(view.len, view.low_bit, lower, upper, select_index)
  }
}
