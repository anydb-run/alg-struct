use eliasfano::EliasFano;
use ptr_mph::{Error, PtrMph, PtrMphRef};

fn gen_hashes(count: usize, seed: u64) -> Vec<u64> {
  let mut out = Vec::with_capacity(count);
  let mut x = seed;
  for i in 0..count {
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    out.push(x.wrapping_add(i as u64));
  }
  out
}

#[test]
fn from_bytes_single_validation_roundtrip_and_rejection() {
  for &n in &[0usize, 1, 2, 17, 64, 512, 20_000] {
    let hash_li = gen_hashes(n, 0x9E37_79B9_7F4A_7C15 ^ (n as u64));
    let mph = PtrMph::from_hashes(&hash_li).expect("build table");
    let raw = mph.to_bytes();

    let decoded = PtrMph::from_bytes(&raw).expect("decode owned");
    assert_eq!(decoded, mph);

    // Unaligned borrowed view equivalence.
    let mut unaligned = vec![0x5Au8; raw.len() + 5];
    unaligned[3..3 + raw.len()].copy_from_slice(&raw);
    let view = PtrMphRef::from_bytes(&unaligned[3..3 + raw.len()]).expect("decode view");
    assert_eq!(view.len(), n);

    if n == 0 {
      assert_eq!(decoded.index_hash(0), 0);
      assert_eq!(view.index_hash(u64::MAX), 0);
      continue;
    }

    let mut seen = vec![false; n];
    for &h in &hash_li {
      let slot = decoded.index_hash(h);
      assert_eq!(view.index_hash(h), slot);
      assert!(slot < n);
      assert!(!seen[slot], "collision at slot {slot}");
      seen[slot] = true;
    }
    assert!(seen.into_iter().all(|v| v));
  }

  // Corrupt embedded Elias-Fano header / payload inside PTMH wire bytes.
  let hashes = gen_hashes(1_000, 0x1234_5678_9ABC_DEF0);
  let raw = PtrMph::from_hashes(&hashes).unwrap().to_bytes();
  let bucket_count = u64::from_le_bytes(raw[16..24].try_into().unwrap()) as usize;
  let ef_off = 48 + bucket_count;

  let mut bad_ef_magic = raw.clone();
  bad_ef_magic[ef_off] ^= 0xFF;
  assert_eq!(PtrMph::from_bytes(&bad_ef_magic), Err(Error::InvalidLayout));
  assert!(matches!(
    PtrMphRef::from_bytes(&bad_ef_magic),
    Err(Error::InvalidLayout)
  ));

  let mut bad_ef_body = raw;
  let last = bad_ef_body.len() - 1;
  bad_ef_body[last] ^= 0xFF;
  assert_eq!(PtrMph::from_bytes(&bad_ef_body), Err(Error::InvalidLayout));

  // Reject remap with value >= len.
  let bad_remap = EliasFano::from_sorted(&[0, 3]).unwrap().to_bytes();
  let mut crafted = Vec::new();
  crafted.extend_from_slice(b"PTMH");
  crafted.push(1);
  crafted.extend_from_slice(&[0, 0, 0]);
  crafted.extend_from_slice(&3u64.to_le_bytes());
  crafted.extend_from_slice(&2u64.to_le_bytes());
  crafted.extend_from_slice(&5u64.to_le_bytes());
  crafted.extend_from_slice(&0u64.to_le_bytes());
  crafted.extend_from_slice(&(bad_remap.len() as u64).to_le_bytes());
  crafted.extend_from_slice(&[0, 0]);
  crafted.extend_from_slice(&bad_remap);
  assert_eq!(PtrMph::from_bytes(&crafted), Err(Error::InvalidLayout));
}

#[test]
fn index_batch_single_dispatch_parity_all_remainders_and_non_members() {
  // Empty and single-key batch cases fill zeros accurately.
  let empty = PtrMph::from_hashes(&[]).unwrap();
  let mut buf = [99usize; 9];
  empty.index_batch(&[1, 2, 3, 4, 5, 6, 7, 8, 9], &mut buf);
  assert_eq!(buf, [0usize; 9]);

  let single = PtrMph::from_hashes(&[42]).unwrap();
  let mut buf_single = [77usize; 7];
  single.index_batch(&[42, 0, 1, 2, 3, 4, 5], &mut buf_single);
  assert_eq!(buf_single, [0usize; 7]);

  // Large table with non-trivial Elias-Fano remap: test every mod-4 remainder and 10_003 batch.
  let n = 10_003usize;
  let member_hashes = gen_hashes(n, 0xCAFE_BABE_DEAD_BEEF);
  let non_member_hashes = gen_hashes(2_000, 0xFEED_FACE_1122_3344);
  let mph = PtrMph::from_hashes(&member_hashes).unwrap();
  let raw = mph.to_bytes();
  let mut padded = vec![0u8; raw.len() + 2];
  padded[1..1 + raw.len()].copy_from_slice(&raw);
  let view = PtrMphRef::from_bytes(&padded[1..1 + raw.len()]).unwrap();

  let mut probe_hashes = member_hashes.clone();
  probe_hashes.extend_from_slice(&non_member_hashes);

  for len in 0..=37 {
    let slice = &probe_hashes[..len];
    let mut simd_owned = vec![usize::MAX; len];
    let mut scalar_owned = vec![usize::MAX; len];
    let mut simd_view = vec![usize::MAX; len];
    let mut scalar_view = vec![usize::MAX; len];

    mph.index_batch(slice, &mut simd_owned);
    mph.index_batch_scalar(slice, &mut scalar_owned);
    view.index_batch(slice, &mut simd_view);
    view.index_batch_scalar(slice, &mut scalar_view);

    assert_eq!(simd_owned, scalar_owned, "owned parity len={len}");
    assert_eq!(simd_view, scalar_owned, "view parity len={len}");
    assert_eq!(scalar_view, scalar_owned, "view scalar parity len={len}");
    assert!(simd_owned.iter().all(|&slot| slot < n));
  }

  let mut full_simd = vec![0usize; probe_hashes.len()];
  let mut full_scalar = vec![0usize; probe_hashes.len()];
  view.index_batch(&probe_hashes, &mut full_simd);
  view.index_batch_scalar(&probe_hashes, &mut full_scalar);
  assert_eq!(full_simd, full_scalar);
  assert!(full_simd.iter().all(|&slot| slot < n));

  // Verify shorter output slice only touches prefix `out.len()`.
  let mut prefix_out = [usize::MAX; 11];
  view.index_batch(&probe_hashes, &mut prefix_out);
  assert_eq!(&prefix_out[..], &full_simd[..11]);
}
