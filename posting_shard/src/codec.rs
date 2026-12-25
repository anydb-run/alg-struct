//! Adaptive dual-mode posting shard codec and zero-expansion intersection.

use eliasfano::{EliasFano, EliasFanoRef};
use roaring::RoaringBitmap;

use crate::error::ShardErr;

/// Current on-disk wire format version for encoded posting shards.
pub const SHARD_VERSION: u8 = 1;

/// Codec tag for a serialized [`RoaringBitmap`] shard payload.
pub const CODEC_ROARING: u8 = 0;

/// Codec tag for a sparse [`EliasFano`] shard payload.
pub const CODEC_ELIAS_FANO: u8 = 3;

/// Default cardinality threshold below which [`encode_shard`] evaluates `EliasFano`.
pub const DEFAULT_MAX_EF_CARD: u64 = 2_048;

/// Encodes one posting shard, choosing `EliasFano` deterministically when the
/// cardinality is within `1..=max_ef_card` and its byte size is strictly smaller
/// than the serialized `RoaringBitmap`.
pub fn encode_shard(bitmap: &RoaringBitmap, max_ef_card: u64) -> Result<Vec<u8>, ShardErr> {
  let roaring_size = bitmap.serialized_size();
  let card = bitmap.len();
  if card > 0 && card <= max_ef_card {
    let sorted: Vec<u32> = bitmap.iter().collect();
    let ef = EliasFano::from_sorted_u32(&sorted)
      .map_err(|_| ShardErr::Corrupt("eliasfano encode input"))?;
    if ef.bytes() < roaring_size {
      let mut out = Vec::with_capacity(2 + ef.bytes());
      out.push(SHARD_VERSION);
      out.push(CODEC_ELIAS_FANO);
      ef.encode_to(&mut out);
      return Ok(out);
    }
  }
  let mut out = Vec::with_capacity(2 + roaring_size);
  out.push(SHARD_VERSION);
  out.push(CODEC_ROARING);
  bitmap
    .serialize_into(&mut out)
    .map_err(|_| ShardErr::Corrupt("roaring encode"))?;
  Ok(out)
}

/// Decodes and validates one compressed posting shard, rejecting any offset
/// strictly greater than `max_offset` (or exceeding `u32::MAX`).
pub fn decode_shard(raw: &[u8], max_offset: u64) -> Result<RoaringBitmap, ShardErr> {
  match posting(raw, max_offset)? {
    Posting::Bitmap(bitmap) => Ok(bitmap),
    Posting::Sparse(ef) => Ok(ef.iter().map(|doc| doc as u32).collect()),
  }
}

/// Intersects `candidate` in place with one encoded shard, avoiding full
/// `RoaringBitmap` expansion for sparse `EliasFano` payloads.
pub fn intersect_shard(
  candidate: &mut RoaringBitmap,
  raw: &[u8],
  max_offset: u64,
) -> Result<(), ShardErr> {
  match posting(raw, max_offset)? {
    Posting::Bitmap(bitmap) => *candidate &= bitmap,
    Posting::Sparse(ef) => *candidate = intersect_sparse(candidate, ef),
  }
  Ok(())
}

enum Posting<'a> {
  Bitmap(RoaringBitmap),
  Sparse(EliasFanoRef<'a>),
}

/// Validates version, codec tag, payload integrity, trailing bytes, and offset bounds.
fn posting(raw: &[u8], max_offset: u64) -> Result<Posting<'_>, ShardErr> {
  let (codec, body) = version_and_codec(raw)?;
  match codec {
    CODEC_ROARING => {
      let mut rest = body;
      let bitmap = RoaringBitmap::deserialize_from(&mut rest)
        .map_err(|_| ShardErr::Corrupt("roaring posting shard"))?;
      if !rest.is_empty() {
        return Err(ShardErr::Corrupt("posting shard trailing bytes"));
      }
      check_offset(bitmap.max().map(u64::from), max_offset)?;
      Ok(Posting::Bitmap(bitmap))
    }
    CODEC_ELIAS_FANO => {
      let ef =
        EliasFanoRef::from_bytes(body).map_err(|_| ShardErr::Corrupt("eliasfano posting shard"))?;
      // `from_bytes` validates non-decreasing order, so `max_val` bounds all elements.
      check_offset(ef.max_val(), max_offset)?;
      Ok(Posting::Sparse(ef))
    }
    _ => Err(ShardErr::UnsupportedCodec(codec)),
  }
}

fn version_and_codec(raw: &[u8]) -> Result<(u8, &[u8]), ShardErr> {
  let (&version, rest) = raw
    .split_first()
    .ok_or(ShardErr::Corrupt("posting shard"))?;
  if version != SHARD_VERSION {
    return Err(ShardErr::Corrupt("posting shard version"));
  }
  let (&codec, body) = rest
    .split_first()
    .ok_or(ShardErr::Corrupt("posting shard"))?;
  Ok((codec, body))
}

fn check_offset(max_val: Option<u64>, max_offset: u64) -> Result<(), ShardErr> {
  let limit = max_offset.min(u64::from(u32::MAX));
  if let Some(offset) = max_val
    && offset > limit
  {
    return Err(ShardErr::OffsetOutOfRange { offset, max_offset });
  }
  Ok(())
}

fn intersect_sparse(candidate: &RoaringBitmap, ef: EliasFanoRef<'_>) -> RoaringBitmap {
  if candidate.is_empty() || ef.is_empty() {
    return RoaringBitmap::new();
  }
  // A select-index seek costs several sequential comparisons. Use it only
  // when there are enough postings to skip per surviving candidate.
  const SEEK_RATIO: u64 = 8;
  let count = candidate.len();
  let len = ef.len() as u64;
  if count > len {
    return ef
      .iter()
      .map(|x| x as u32)
      .filter(|&x| candidate.contains(x))
      .collect();
  }
  let mut out = RoaringBitmap::new();
  let mut it = candidate.iter();
  if count <= len / SEEK_RATIO {
    while let Some(x) = it.next() {
      let Some((_, next)) = ef.next_geq(u64::from(x)) else {
        break;
      };
      if next == u64::from(x) {
        out.insert(x);
      } else {
        it.advance_to(next as u32);
      }
    }
  } else {
    let mut current = it.next();
    for doc in ef.iter() {
      let x = doc as u32;
      while current.is_some_and(|v| v < x) {
        current = it.next();
      }
      let Some(v) = current else { break };
      if v == x {
        out.insert(x);
        current = it.next();
      }
    }
  }
  out
}
