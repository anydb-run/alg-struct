//! Safe portable SIMD helpers for batch hash mixing and pilot slot derivation.

use fearless_simd::{Level, Simd, SimdBase, dispatch, u64x4};

use crate::{
  PtrMphRef,
  hash::{MIX_A, MIX_B, MIX_C, MIX_C2, reduce_slot},
};

/// Returns the active `fearless_simd` dispatch level.
///
/// Uses runtime feature detection under `std` and the static target baseline
/// in `no_std` builds.
#[inline(always)]
fn simd_level() -> Level {
  #[cfg(feature = "std")]
  {
    Level::new()
  }
  #[cfg(not(feature = "std"))]
  {
    Level::baseline()
  }
}

#[inline(always)]
fn mix64_4_impl<S: Simd>(simd: S, raw: &[u64; 4], seed: u64) -> [u64; 4] {
  let mut x = u64x4::load_array_ref(simd, raw) ^ seed;
  x ^= x >> 30;
  x *= MIX_A;
  x ^= x >> 27;
  x *= MIX_B;
  x ^= x >> 31;
  let mut out = [0u64; 4];
  x.store_array(&mut out);
  out
}

#[inline(always)]
fn slot_mix_4_impl<S: Simd>(simd: S, hash: &[u64; 4], pilot: &[u64; 4]) -> [u64; 4] {
  let h = u64x4::load_array_ref(simd, hash);
  let hp = u64x4::load_array_ref(simd, pilot) * MIX_C;
  let mixed = (h ^ hp) * MIX_C2;
  let mut out = [0u64; 4];
  mixed.store_array(&mut out);
  out
}

#[inline(always)]
fn index_batch_impl<S: Simd>(
  simd: S,
  table: &PtrMphRef<'_>,
  hash_chunk_li: &[[u64; 4]],
  out_chunk_li: &mut [[usize; 4]],
) {
  for (raw_chunk, dst_chunk) in hash_chunk_li.iter().zip(out_chunk_li.iter_mut()) {
    let h_arr = mix64_4_impl(simd, raw_chunk, table.seed);
    let mut pilot_arr = [0u64; 4];
    for k in 0..4 {
      let bucket = table.bucket_fn.bucket(h_arr[k]);
      pilot_arr[k] = table.pilot_li[bucket] as u64;
    }
    let mixed_arr = slot_mix_4_impl(simd, &h_arr, &pilot_arr);
    for k in 0..4 {
      let slot = reduce_slot(mixed_arr[k], table.slot_count);
      dst_chunk[k] = table.remap_slot(slot);
    }
  }
}

/// Processes 4-key chunks using a single `fearless_simd` level detection and dispatch.
#[inline]
pub(crate) fn index_batch_chunks(
  table: &PtrMphRef<'_>,
  hash_chunk_li: &[[u64; 4]],
  out_chunk_li: &mut [[usize; 4]],
) {
  let level = simd_level();
  dispatch!(level, simd => index_batch_impl(simd, table, hash_chunk_li, out_chunk_li));
}
