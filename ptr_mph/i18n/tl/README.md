# ptr_mph

Isang PtrHash minimal perfect hashing library para sa static na set ng natatanging key, na sumusuporta sa `no_std` at zero-copy borrowed views; gumagamit ng [eliasfano](https://crates.io/crates/eliasfano) para sa compressed overflow remapping, nagbibigay ng byte-key hashing sa pamamagitan ng [ihash](https://crates.io/crates/ihash), at gumagamit ng [fearless_simd](https://crates.io/crates/fearless_simd) para pabilisin ang batch hash mixing at pagkuwenta ng mga guide value.

Angkop sa mga sangkot na nangangailangan ng mababang memory footprint at constant-time na paghahanap, tulad ng dictionary indexing, static routing tables, at read-only key-value snapshots.

${ ./bench.md }

## Mga Feature

- Gumagamit ng fixed-width guide values at 60/30 skewed binning strategy; inuunang ilalagay ang mga malaking bin na kasama ang bounded cuckoo eviction
- Ang mga overflow slot ay naka-encode gamit ang [eliasfano](https://crates.io/crates/eliasfano) bilang monotonically non-decreasing sequence, na sumusuporta sa zero-copy borrowed queries
- Sa build time, sinusuri ang mga duplicate na hash at tinatanggihan ang input upang maiwasan ang mga silent conflict
- Kasama sa serialization format ang magic number at version check; sa decoding phase, mahigpit na bineberipika ang mga header field, length boundary, at remapping value range
- Nagbibigay ng `PtrMphRef` na direktang umhiram ng mga serialized byte nang walang karagdagang memory allocation o alignment requirement
- Purong safe na Rust implementation, walang `unsafe`

## Halimbawa ng Paggamit

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Bumuo ng isang minimal perfect hash table mula sa isang static na set ng string key.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Patunayan na ang bawat key ay natatanging naka-map sa isang slot sa loob ng 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Gamitin ang SIMD para sa batch mixing sa paghahanap ng index.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Bumuo ng zero-copy view nang direkta mula sa mga serialized byte.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Paglalarawan ng Interface

- `PtrMph`: isang minimal perfect hash table na nagmamay-ari ng underlying storage; nagbibigay ng `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, at `as_ref`
- `PtrMphRef`: isang zero-copy read-only view na nakabase sa mga serialized byte o `PtrMph`; nagbibigay ng `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, at `is_empty`
- `Error`: isang error enum na ibinabalik kapag nabigo ang pagbuo o pag-decode; nagpapatupad ng `Display` at `core::error::Error`
