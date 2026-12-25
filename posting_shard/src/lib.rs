//! Adaptive Elias-Fano and RoaringBitmap posting-list shard codec with
//! zero-expansion intersection and bucketed 64-bit document identifier sets.

#![forbid(unsafe_code)]

mod codec;
mod doc_set;
mod error;

pub use codec::{
  CODEC_ELIAS_FANO, CODEC_ROARING, DEFAULT_MAX_EF_CARD, SHARD_VERSION, decode_shard, encode_shard,
  intersect_shard,
};
pub use doc_set::ShardedDocSet;
pub use error::ShardErr;
