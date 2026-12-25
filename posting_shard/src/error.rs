//! Error types for posting shard encoding, decoding, and intersection.

use thiserror::Error;

/// Failure returned while encoding, decoding, or intersecting a posting shard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum ShardErr {
  /// Encoded header, payload, or trailing bytes do not match the wire format.
  #[error("corrupt posting shard: {0}")]
  Corrupt(&'static str),

  /// Shard header carries a codec tag not supported by this build.
  #[error("unsupported posting shard codec {0}")]
  UnsupportedCodec(u8),

  /// Decoded shard contains an offset exceeding the caller-specified maximum.
  #[error("posting shard offset {offset} exceeds max {max_offset}")]
  OffsetOutOfRange { offset: u64, max_offset: u64 },
}
