//! Safe portable SIMD helpers for batch hash mixing and pilot slot derivation.

use fearless_simd::{Level, Simd, SimdBase, dispatch, u64x4};

use crate::hash::{MIX_A, MIX_B, MIX_C, MIX_C2};

/// Returns the active `fearless_simd` dispatch level.
///
/// Uses runtime feature detection under `std` and the static target baseline
/// in `no_std` builds.
#[inline(always)]
pub(crate) fn simd_level() -> Level {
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

/// Mixes four input hashes with `seed` using `u64x4` lanes.
#[inline]
pub(crate) fn mix64_u64x4(raw: &[u64; 4], seed: u64) -> [u64; 4] {
  let level = simd_level();
  dispatch!(level, simd => mix64_4_impl(simd, raw, seed))
}

/// Combines four mixed key hashes with four pilot bytes using `u64x4` lanes.
#[inline]
pub(crate) fn slot_mix_u64x4(hash: &[u64; 4], pilot: &[u64; 4]) -> [u64; 4] {
  let level = simd_level();
  dispatch!(level, simd => slot_mix_4_impl(simd, hash, pilot))
}
