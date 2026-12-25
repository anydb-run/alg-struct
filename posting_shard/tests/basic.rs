use eliasfano::{EliasFano, EliasFanoRef};
use posting_shard::{
  CODEC_ELIAS_FANO, CODEC_ROARING, DEFAULT_MAX_EF_CARD, SHARD_VERSION, ShardErr, ShardedDocSet,
  decode_shard, encode_shard, intersect_shard,
};
use roaring::RoaringBitmap;

struct Rng(u64);

impl Rng {
  fn next_u64(&mut self) -> u64 {
    let mut x = self.0;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    self.0 = x;
    x
  }

  fn next_range(&mut self, upper: u64) -> u64 {
    self.next_u64() % upper
  }
}

const MAX_16BIT_OFFSET: u64 = ShardedDocSet::<16>::MAX_OFFSET;

#[test]
fn empty_and_single_element_round_trip() -> Result<(), ShardErr> {
  let empty = RoaringBitmap::new();
  let empty_raw = encode_shard(&empty, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(empty_raw[0], SHARD_VERSION);
  assert_eq!(empty_raw[1], CODEC_ROARING);
  assert!(decode_shard(&empty_raw, MAX_16BIT_OFFSET)?.is_empty());

  let mut candidate = RoaringBitmap::new();
  candidate.insert_range(0..32);
  intersect_shard(&mut candidate, &empty_raw, MAX_16BIT_OFFSET)?;
  assert!(candidate.is_empty());

  for offset in [0_u32, 1, 42, MAX_16BIT_OFFSET as u32] {
    let mut single = RoaringBitmap::new();
    single.insert(offset);
    let raw = encode_shard(&single, DEFAULT_MAX_EF_CARD)?;
    assert_eq!(raw[0], SHARD_VERSION);
    let decoded = decode_shard(&raw, MAX_16BIT_OFFSET)?;
    assert_eq!(decoded, single);

    let mut hit = single.clone();
    hit.insert(offset.saturating_add(1).min(MAX_16BIT_OFFSET as u32));
    intersect_shard(&mut hit, &raw, MAX_16BIT_OFFSET)?;
    assert_eq!(hit, single);
  }
  Ok(())
}

#[test]
fn adaptive_codec_selection_and_wire_compatibility() -> Result<(), ShardErr> {
  // Widely spaced sparse offsets compress smaller with Elias-Fano.
  let mut sparse = RoaringBitmap::new();
  for i in 0..200_u32 {
    sparse.insert(i * 300 + 7);
  }
  let sparse_raw = encode_shard(&sparse, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(sparse_raw[0], SHARD_VERSION);
  assert_eq!(sparse_raw[1], CODEC_ELIAS_FANO);
  let ef_view = match EliasFanoRef::from_bytes(&sparse_raw[2..]) {
    Ok(view) => view,
    Err(err) => panic!("eliasfano wire payload must decode directly: {err}"),
  };
  let ef_items: Vec<u32> = ef_view.iter().map(|v| v as u32).collect();
  assert_eq!(ef_items, sparse.iter().collect::<Vec<_>>());
  assert_eq!(decode_shard(&sparse_raw, MAX_16BIT_OFFSET)?, sparse);

  // Forced Roaring via max_ef_card = 0 must decode identically.
  let forced_roaring = encode_shard(&sparse, 0)?;
  assert_eq!(forced_roaring[0], SHARD_VERSION);
  assert_eq!(forced_roaring[1], CODEC_ROARING);
  let mut cursor = &forced_roaring[2..];
  let direct_roaring = match RoaringBitmap::deserialize_from(&mut cursor) {
    Ok(bm) => bm,
    Err(err) => panic!("roaring wire payload must decode directly: {err}"),
  };
  assert!(cursor.is_empty());
  assert_eq!(direct_roaring, sparse);
  assert_eq!(decode_shard(&forced_roaring, MAX_16BIT_OFFSET)?, sparse);

  // Compact contiguous run (10 elements) fits smaller in Roaring array container
  // than Elias-Fano header + payload, so CODEC_ROARING is selected.
  let mut tiny_dense = RoaringBitmap::new();
  tiny_dense.insert_range(0..10);
  let tiny_raw = encode_shard(&tiny_dense, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(tiny_raw[1], CODEC_ROARING);
  assert_eq!(decode_shard(&tiny_raw, MAX_16BIT_OFFSET)?, tiny_dense);

  // Above max_ef_card (2049 sparse elements) must choose RoaringBitmap.
  let mut above_cap = RoaringBitmap::new();
  for i in 0..2_049_u32 {
    above_cap.insert(i * 31);
  }
  let above_raw = encode_shard(&above_cap, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(above_raw[1], CODEC_ROARING);
  assert_eq!(decode_shard(&above_raw, MAX_16BIT_OFFSET)?, above_cap);

  // At exact boundary max_ef_card = 2048 with wide spacing, Elias-Fano wins.
  let mut at_cap = RoaringBitmap::new();
  for i in 0..2_048_u32 {
    at_cap.insert(i * 31);
  }
  let at_raw = encode_shard(&at_cap, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(at_raw[1], CODEC_ELIAS_FANO);
  assert_eq!(decode_shard(&at_raw, MAX_16BIT_OFFSET)?, at_cap);
  Ok(())
}

#[test]
fn intersect_shard_covers_seek_ratio_and_two_pointer_branches() -> Result<(), ShardErr> {
  // Build a sparse shard with 400 elements so len / SEEK_RATIO (8) = 50.
  let mut shard_bm = RoaringBitmap::new();
  for i in 0..400_u32 {
    shard_bm.insert(100 + i * 160);
  }
  let shard_raw = encode_shard(&shard_bm, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(shard_raw[1], CODEC_ELIAS_FANO);

  // 1) count <= len / SEEK_RATIO (12 <= 50): select-index next_geq + advance_to path.
  let mut seek_cand = RoaringBitmap::new();
  seek_cand.insert(0);
  seek_cand.insert(100);
  seek_cand.insert(101);
  seek_cand.insert(100 + 7 * 160);
  seek_cand.insert(100 + 7 * 160 + 5);
  seek_cand.insert(100 + 200 * 160);
  seek_cand.insert(100 + 399 * 160);
  seek_cand.insert(65_530);
  let want_seek = &seek_cand & &shard_bm;
  intersect_shard(&mut seek_cand, &shard_raw, MAX_16BIT_OFFSET)?;
  assert_eq!(seek_cand, want_seek);

  // Exact SEEK_RATIO boundary: count == 50 == len / 8.
  let mut eq_boundary = RoaringBitmap::new();
  for i in 0..50_u32 {
    eq_boundary.insert(100 + i * 320);
  }
  let want_eq = &eq_boundary & &shard_bm;
  intersect_shard(&mut eq_boundary, &shard_raw, MAX_16BIT_OFFSET)?;
  assert_eq!(eq_boundary, want_eq);

  // 2) len / SEEK_RATIO < count <= len (51..=400): two-pointer linear merge path.
  let mut merge_cand = RoaringBitmap::new();
  for i in 0..51_u32 {
    merge_cand.insert(100 + i * 240);
  }
  let want_merge = &merge_cand & &shard_bm;
  intersect_shard(&mut merge_cand, &shard_raw, MAX_16BIT_OFFSET)?;
  assert_eq!(merge_cand, want_merge);

  // Exact equal cardinality: count == len (400 == 400).
  let mut same_card = RoaringBitmap::new();
  for i in 0..400_u32 {
    same_card.insert(100 + i * 160 + (i % 2));
  }
  let want_same = &same_card & &shard_bm;
  intersect_shard(&mut same_card, &shard_raw, MAX_16BIT_OFFSET)?;
  assert_eq!(same_card, want_same);

  // 3) count > len: iterates Elias-Fano and probes candidate bitmap.
  let mut large_cand = RoaringBitmap::new();
  large_cand.insert_range(0..10_000);
  let want_large = &large_cand & &shard_bm;
  intersect_shard(&mut large_cand, &shard_raw, MAX_16BIT_OFFSET)?;
  assert_eq!(large_cand, want_large);

  // 4) Empty candidate stays empty on valid shard.
  let mut empty_cand = RoaringBitmap::new();
  intersect_shard(&mut empty_cand, &shard_raw, MAX_16BIT_OFFSET)?;
  assert!(empty_cand.is_empty());

  // 5) Dense CODEC_ROARING intersection path.
  let mut dense_bm = RoaringBitmap::new();
  dense_bm.insert_range(500..4_500);
  let dense_raw = encode_shard(&dense_bm, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(dense_raw[1], CODEC_ROARING);
  let mut dense_cand = RoaringBitmap::new();
  dense_cand.insert_range(0..1_000);
  let want_dense = &dense_cand & &dense_bm;
  intersect_shard(&mut dense_cand, &dense_raw, MAX_16BIT_OFFSET)?;
  assert_eq!(dense_cand, want_dense);
  Ok(())
}

#[test]
fn randomized_intersection_parity() -> Result<(), ShardErr> {
  let mut rng = Rng(0xA11D_B5EE_2026_1225);
  for case in 0..48 {
    let mut shard = RoaringBitmap::new();
    let shard_len = match case % 4 {
      0 => 1,
      1 => 1 + rng.next_range(64),
      2 => 65 + rng.next_range(1_900),
      _ => 2_100 + rng.next_range(1_000),
    };
    for _ in 0..shard_len {
      shard.insert(rng.next_range(MAX_16BIT_OFFSET + 1) as u32);
    }
    let raw = encode_shard(&shard, DEFAULT_MAX_EF_CARD)?;
    assert_eq!(decode_shard(&raw, MAX_16BIT_OFFSET)?, shard);

    for cand_mode in 0..4 {
      let mut cand = RoaringBitmap::new();
      let cand_len = match cand_mode {
        0 => 0,
        1 => 1 + rng.next_range(16),
        2 => 20 + rng.next_range(500),
        _ => 1_000 + rng.next_range(3_000),
      };
      for _ in 0..cand_len {
        cand.insert(rng.next_range(MAX_16BIT_OFFSET + 1) as u32);
      }
      let expected = &cand & &shard;
      intersect_shard(&mut cand, &raw, MAX_16BIT_OFFSET)?;
      assert_eq!(cand, expected);
    }
  }
  Ok(())
}

#[test]
fn corrupt_unsupported_and_out_of_range_rejected() -> Result<(), ShardErr> {
  // Empty and 1-byte buffers.
  assert!(matches!(
    decode_shard(&[], MAX_16BIT_OFFSET),
    Err(ShardErr::Corrupt(_))
  ));
  assert!(matches!(
    decode_shard(&[SHARD_VERSION], MAX_16BIT_OFFSET),
    Err(ShardErr::Corrupt(_))
  ));

  // Unsupported version.
  let mut sample = RoaringBitmap::new();
  sample.insert(5);
  let valid_roaring = encode_shard(&sample, 0)?;
  let mut bad_ver = valid_roaring.clone();
  bad_ver[0] = SHARD_VERSION + 1;
  assert!(matches!(
    decode_shard(&bad_ver, MAX_16BIT_OFFSET),
    Err(ShardErr::Corrupt(_))
  ));

  // Unsupported codec tags (e.g. reserved TF=1, BLOCK_MAX=2, unknown=99).
  for tag in [1_u8, 2, 99] {
    let mut bad_codec = valid_roaring.clone();
    bad_codec[1] = tag;
    assert_eq!(
      decode_shard(&bad_codec, MAX_16BIT_OFFSET),
      Err(ShardErr::UnsupportedCodec(tag))
    );
    let mut cand = RoaringBitmap::new();
    assert_eq!(
      intersect_shard(&mut cand, &bad_codec, MAX_16BIT_OFFSET),
      Err(ShardErr::UnsupportedCodec(tag))
    );
  }

  // Trailing bytes on Roaring payload.
  let mut roaring_trailing = valid_roaring.clone();
  roaring_trailing.push(0xAA);
  assert!(matches!(
    decode_shard(&roaring_trailing, MAX_16BIT_OFFSET),
    Err(ShardErr::Corrupt(_))
  ));
  let mut empty_cand = RoaringBitmap::new();
  assert!(matches!(
    intersect_shard(&mut empty_cand, &roaring_trailing, MAX_16BIT_OFFSET),
    Err(ShardErr::Corrupt(_))
  ));

  // Trailing bytes and corrupt payload on Elias-Fano shard.
  let mut sparse = RoaringBitmap::new();
  for i in 0..100_u32 {
    sparse.insert(i * 400);
  }
  let valid_ef = encode_shard(&sparse, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(valid_ef[1], CODEC_ELIAS_FANO);
  let mut ef_trailing = valid_ef.clone();
  ef_trailing.push(0);
  assert!(matches!(
    decode_shard(&ef_trailing, MAX_16BIT_OFFSET),
    Err(ShardErr::Corrupt(_))
  ));

  let bad_ef = [SHARD_VERSION, CODEC_ELIAS_FANO, b'E', b'L', b'F', b'N', 99];
  assert!(matches!(
    decode_shard(&bad_ef, MAX_16BIT_OFFSET),
    Err(ShardErr::Corrupt(_))
  ));

  // Out-of-range offsets for both Roaring and Elias-Fano shards.
  let mut oob_bm = RoaringBitmap::new();
  for i in 0..100_u32 {
    oob_bm.insert(i * 600);
  }
  oob_bm.insert(MAX_16BIT_OFFSET as u32 + 1);

  let oob_roaring = encode_shard(&oob_bm, 0)?;
  assert_eq!(
    decode_shard(&oob_roaring, MAX_16BIT_OFFSET),
    Err(ShardErr::OffsetOutOfRange {
      offset: MAX_16BIT_OFFSET + 1,
      max_offset: MAX_16BIT_OFFSET,
    })
  );

  let oob_ef = encode_shard(&oob_bm, DEFAULT_MAX_EF_CARD)?;
  assert_eq!(oob_ef[1], CODEC_ELIAS_FANO);
  assert_eq!(
    decode_shard(&oob_ef, MAX_16BIT_OFFSET),
    Err(ShardErr::OffsetOutOfRange {
      offset: MAX_16BIT_OFFSET + 1,
      max_offset: MAX_16BIT_OFFSET,
    })
  );
  let mut cand = RoaringBitmap::new();
  assert_eq!(
    intersect_shard(&mut cand, &oob_ef, MAX_16BIT_OFFSET),
    Err(ShardErr::OffsetOutOfRange {
      offset: MAX_16BIT_OFFSET + 1,
      max_offset: MAX_16BIT_OFFSET,
    })
  );

  // An Elias-Fano value above u32::MAX must never silently truncate to u32.
  let ef_over_u32 = match EliasFano::from_sorted(&[1, 1_u64 << 32]) {
    Ok(ef) => ef,
    Err(err) => panic!("build u64 EliasFano: {err}"),
  };
  let mut raw_over_u32 = vec![SHARD_VERSION, CODEC_ELIAS_FANO];
  ef_over_u32.encode_to(&mut raw_over_u32);
  assert_eq!(
    decode_shard(&raw_over_u32, u64::MAX),
    Err(ShardErr::OffsetOutOfRange {
      offset: 1_u64 << 32,
      max_offset: u64::MAX,
    })
  );
  Ok(())
}

#[test]
fn sharded_doc_set_operations_and_chunk_accessors() -> Result<(), ShardErr> {
  let mut a = ShardedDocSet::<16>::default();
  assert!(a.is_empty());
  assert_eq!(a.len(), 0);
  assert_eq!(a.chunk_cnt(), 0);

  a.insert(0);
  a.insert(65_535);
  a.insert(65_536);
  a.insert(u64::MAX);
  assert!(!a.is_empty());
  assert_eq!(a.len(), 4);
  assert_eq!(a.chunk_cnt(), 3);
  assert!(a.contains(0));
  assert!(a.contains(65_535));
  assert!(a.contains(65_536));
  assert!(a.contains(u64::MAX));
  assert!(!a.contains(1));
  assert_eq!(
    a.iter().collect::<Vec<_>>(),
    vec![0, 65_535, 65_536, u64::MAX]
  );

  assert!(!a.remove(123));
  assert!(a.remove(65_536));
  assert_eq!(a.chunk_cnt(), 2);
  assert!(!a.contains_chunk(1));

  let mut b = ShardedDocSet::<16>::new();
  b.insert(65_535);
  b.insert(131_072);

  let mut union = a.clone();
  union.or_assign(&b);
  assert_eq!(
    union.iter().collect::<Vec<_>>(),
    vec![0, 65_535, 131_072, u64::MAX]
  );

  let mut inter = a.clone();
  inter.and_assign(&b);
  assert_eq!(inter.iter().collect::<Vec<_>>(), vec![65_535]);
  assert_eq!(inter.chunk_cnt(), 1);

  let mut diff = a.clone();
  diff.difference_assign(&b);
  assert_eq!(diff.iter().collect::<Vec<_>>(), vec![0, u64::MAX]);
  assert_eq!(diff.chunk_cnt(), 2);

  // Universe boundaries across shards.
  let u0 = ShardedDocSet::<16>::universe(0);
  assert_eq!(u0.iter().collect::<Vec<_>>(), vec![0]);

  let u_edge = ShardedDocSet::<16>::universe(65_536);
  assert_eq!(u_edge.len(), 65_537);
  assert_eq!(u_edge.chunk_cnt(), 2);
  assert!(u_edge.contains(0));
  assert!(u_edge.contains(65_535));
  assert!(u_edge.contains(65_536));
  assert!(!u_edge.contains(65_537));

  // Chunk-level accessors and out-of-range protection.
  let mut chunk_bm = RoaringBitmap::new();
  chunk_bm.insert(10);
  union.union_chunk(2, chunk_bm)?;
  assert_eq!(union.chunk(2).map(RoaringBitmap::len), Some(2));
  assert!(union.chunks().len() == union.chunk_cnt());

  let mut bad_chunk = RoaringBitmap::new();
  bad_chunk.insert(65_536);
  assert_eq!(
    union.union_chunk(3, bad_chunk),
    Err(ShardErr::OffsetOutOfRange {
      offset: 65_536,
      max_offset: MAX_16BIT_OFFSET,
    })
  );

  for (_, bm) in union.chunks_mut() {
    bm.remove(10);
  }
  union.retain_chunks(|_, bm| !bm.is_empty());
  assert!(!union.contains(131_072 + 10));

  // Custom CHUNK_BITS = 32 works without shift overflow.
  let mut wide = ShardedDocSet::<32>::new();
  let high_id = (1_u64 << 32) | u64::from(u32::MAX);
  wide.insert(0);
  wide.insert(high_id);
  assert_eq!(wide.iter().collect::<Vec<_>>(), vec![0, high_id]);
  Ok(())
}
