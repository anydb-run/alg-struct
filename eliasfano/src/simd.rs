//! Portable safe SIMD kernels for batch bit splitting and reconstruction.

use fearless_simd::{Level, Simd, SimdBase, dispatch, u32x8, u64x4};

/// Returns the active `fearless_simd` dispatch level.
///
/// Uses runtime detection with `std`, and the static platform baseline in
/// `no_std` builds where `force_support_fallback` is not enabled.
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
fn split_u64_impl<S: Simd>(
  simd: S,
  src: &[u64],
  low_bit: u8,
  low_mask: u64,
  lo_out: &mut [u64],
  hi_out: &mut [u64],
) {
  let mask_v = u64x4::splat(simd, low_mask);
  let (src_chunks, src_rem) = src.as_chunks::<4>();
  let (lo_chunks, lo_rem) = lo_out.as_chunks_mut::<4>();
  let (hi_chunks, hi_rem) = hi_out.as_chunks_mut::<4>();

  if low_bit == 64 {
    for ((s, lo_dst), hi_dst) in src_chunks
      .iter()
      .zip(lo_chunks.iter_mut())
      .zip(hi_chunks.iter_mut())
    {
      let v = u64x4::load_array_ref(simd, s);
      v.store_array(lo_dst);
      *hi_dst = [0; 4];
    }
    for ((&s, lo_dst), hi_dst) in src_rem.iter().zip(lo_rem.iter_mut()).zip(hi_rem.iter_mut()) {
      *lo_dst = s;
      *hi_dst = 0;
    }
    return;
  }

  let shift = low_bit as u32;
  for ((s, lo_dst), hi_dst) in src_chunks
    .iter()
    .zip(lo_chunks.iter_mut())
    .zip(hi_chunks.iter_mut())
  {
    let v = u64x4::load_array_ref(simd, s);
    (v & mask_v).store_array(lo_dst);
    (v >> shift).store_array(hi_dst);
  }
  for ((&s, lo_dst), hi_dst) in src_rem.iter().zip(lo_rem.iter_mut()).zip(hi_rem.iter_mut()) {
    *lo_dst = s & low_mask;
    *hi_dst = s >> shift;
  }
}

#[inline(always)]
fn split_u32_impl<S: Simd>(
  simd: S,
  src: &[u64],
  low_bit: u8,
  low_mask: u32,
  lo_out: &mut [u64],
  hi_out: &mut [u64],
) {
  let mask_v = u32x8::splat(simd, low_mask);
  let shift = low_bit as u32;
  let (src_chunks, src_rem) = src.as_chunks::<8>();
  let (lo_chunks, lo_rem) = lo_out.as_chunks_mut::<8>();
  let (hi_chunks, hi_rem) = hi_out.as_chunks_mut::<8>();

  for ((s, lo_dst), hi_dst) in src_chunks
    .iter()
    .zip(lo_chunks.iter_mut())
    .zip(hi_chunks.iter_mut())
  {
    let packed = [
      s[0] as u32,
      s[1] as u32,
      s[2] as u32,
      s[3] as u32,
      s[4] as u32,
      s[5] as u32,
      s[6] as u32,
      s[7] as u32,
    ];
    let v = u32x8::load_array(simd, packed);
    let mut lo_arr = [0u32; 8];
    let mut hi_arr = [0u32; 8];
    (v & mask_v).store_array(&mut lo_arr);
    (v >> shift).store_array(&mut hi_arr);
    for k in 0..8 {
      lo_dst[k] = lo_arr[k] as u64;
      hi_dst[k] = hi_arr[k] as u64;
    }
  }
  let mask64 = low_mask as u64;
  for ((&s, lo_dst), hi_dst) in src_rem.iter().zip(lo_rem.iter_mut()).zip(hi_rem.iter_mut()) {
    *lo_dst = s & mask64;
    *hi_dst = s >> shift;
  }
}

/// Splits `src` into low and high parts using `u64x4` lanes.
#[inline]
pub(crate) fn split_lo_hi_u64(
  src: &[u64],
  low_bit: u8,
  low_mask: u64,
  lo_out: &mut [u64],
  hi_out: &mut [u64],
) {
  let level = simd_level();
  dispatch!(level, simd => split_u64_impl(simd, src, low_bit, low_mask, lo_out, hi_out));
}

/// Splits `src` (whose values fit in `u32`) into low and high parts using `u32x8` lanes.
#[inline]
pub(crate) fn split_lo_hi_u32(
  src: &[u64],
  low_bit: u8,
  low_mask: u32,
  lo_out: &mut [u64],
  hi_out: &mut [u64],
) {
  debug_assert!(low_bit < 32);
  let level = simd_level();
  dispatch!(level, simd => split_u32_impl(simd, src, low_bit, low_mask, lo_out, hi_out));
}

#[inline(always)]
fn combine_4_impl<S: Simd>(simd: S, hi: &[u64; 4], lo: &[u64; 4], shift: u32) -> [u64; 4] {
  let hi_v = u64x4::load_array_ref(simd, hi);
  let lo_v = u64x4::load_array_ref(simd, lo);
  let mut out = [0u64; 4];
  ((hi_v << shift) | lo_v).store_array(&mut out);
  out
}

/// Reconstructs four `(hi << low_bit) | lo` values using `u64x4` lanes.
#[inline]
pub(crate) fn combine_u64x4(hi: &[u64; 4], lo: &[u64; 4], low_bit: u8) -> [u64; 4] {
  if low_bit == 64 {
    return *lo;
  }
  if low_bit == 0 {
    return *hi;
  }
  let level = simd_level();
  dispatch!(level, simd => combine_4_impl(simd, hi, lo, low_bit as u32))
}
