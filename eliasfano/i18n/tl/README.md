# eliasfano

Isang siksik na Elias-Fano library para sa pag-encode at pag-decode ng mga monotonikong hindi-pababang `u64` sequence, na sumusuporta sa `no_std` at zero-copy na borrowed view, at gumagamit ng [fearless_simd](https://crates.io/crates/fearless_simd) upang bilisan ang batch na paghihiwalay at pagbabalik ng mga high- at low-order bits.

Angkop sa mga space-sensitive na nakaayos na integer sequence, tulad ng SST block offset index at inverted list.

${ ./bench.md }

## Mga Katangian

- Pinagsasama ang bit-compact na low-order array at unary-encoded na high-order bitmap para sa storage; ang espasyo ay malapit sa information-theoretic lower bound
- Nagsasagawa ng regular na sampling sa `select1` index; sumusuporta sa constant-time na random access at mabilisang successor query
- Ang serialization format ay may magic number at version check; sa yugto ng pag-decode, mahigpit na bineberipika ang haba, padding bits, sampling index, overflow boundary, at monotonicity
- Nagbibigay ng `EliasFanoRef` na direktang humihiram ng mga serialized byte, nang walang karagdagang memory allocation o alignment requirement
- Isang purong safe na implementasyon sa Rust, walang `unsafe`

## Halimbawa ng Paggamit

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Buuin ang monotonikong hindi-pababang offset sequence, tulad ng mga posisyon ng SST block o inverted list.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Random access at successor query.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Batch random access.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Bumuo ng zero-copy view mula sa mga serialized byte.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Paglalarawan ng Interface

- `EliasFano`: Isang encode/decode structure na may underlying storage; nagbibigay ng `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: Isang zero-copy na read-only view na nakabase sa mga serialized byte o `EliasFano`; nagbibigay ng `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: Isang iterator para sa sunud-sunod na pag-traverse sa lahat ng value; nagpapatupad ng `Iterator` at `ExactSizeIterator`
- `Error`: Isang error enum na ibinabalik kapag nabigo ang encoding o validation; nagpapatupad ng `Display` at `core::error::Error`
