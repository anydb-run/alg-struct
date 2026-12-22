//! Canonical LEB128 varint encoding and strict zero-panic decoding.

use alloc::vec::Vec;

use crate::error::Error;

/// Encodes a `u32` value as canonical little-endian base-128 varint.
#[inline]
pub(crate) fn encode_u32(mut val: u32, out: &mut Vec<u8>) {
  while val >= 0x80 {
    out.push((val as u8) | 0x80);
    val >>= 7;
  }
  out.push(val as u8);
}

/// Returns the encoded byte length of `val`.
#[inline]
pub(crate) const fn encoded_len_u32(mut val: u32) -> usize {
  let mut n = 1;
  while val >= 0x80 {
    val >>= 7;
    n += 1;
  }
  n
}

/// Decodes a canonical `u32` varint from `buf`, returning `(value, consumed)`.
#[inline]
pub(crate) fn decode_u32(buf: &[u8]) -> Result<(usize, usize), Error> {
  let mut result = 0u32;
  let mut shift = 0u32;
  for (idx, &byte) in buf.iter().enumerate() {
    if idx == 4 {
      // Final byte of a 32-bit varint must fit in 4 bits and be non-zero.
      if byte == 0 || byte >= 0x10 {
        return Err(Error::CorruptEntry);
      }
      result |= (byte as u32) << 28;
      return Ok((result as usize, 5));
    }
    let low = (byte & 0x7f) as u32;
    if byte < 0x80 {
      if shift > 0 && byte == 0 {
        return Err(Error::CorruptEntry);
      }
      result |= low << shift;
      return Ok((result as usize, idx + 1));
    }
    result |= low << shift;
    shift += 7;
  }
  Err(Error::CorruptEntry)
}
