# flat_ht

Isang library ng vectorized probing flat hash table para sa mga hash join, hash aggregate, at deduplication operator sa database, na isinulat sa purong ligtas na Rust at sumusuporta sa `no_std`. Sa tulong ng [fearless_simd](https://crates.io/crates/fearless_simd), sabay-sabay na tumutugma sa 16 control byte sa bawat pagkakataon, at pinapataas ang cache hit density gamit ang 7-bit fingerprint at 87.5% maximum load factor.

## Mga tampok

- 16-slot na vector control group: sabay-sabay na sinasala ng `match_byte` ang mga control byte, kaya sa isang pagbasa lang ng cache line, matatanggal na ang karamihan sa mga hindi valid na probe
- `FlatMultiMap`: may built-in na embedded row-linked list na nag-i-track ng load sa bawat hash slot; hindi magti-trigger ng walang kabuluhang expansion ang pagkiling dahil sa mga duplicate na key, at magbabalik ng malinaw na error kapag lumampas sa 32-bit index limit
- `FlatGroupTable`: naglalaan ng magkakasunod at siksik na group number para sa hash aggregation at deduplication, habang ang key data ay nananatili sa panlabas na columnar format o memory pool buffer nang hindi kinokopya
- 0 `unsafe` na implementasyon, sumusuporta sa `no_std` kasama ang `alloc`

## Halimbawa ng paggamit

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Multi-value map para sa hash join build side, sumusuporta sa mga duplicate na key at null row.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Siksik na group-number table para sa hash aggregation at deduplication.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Paglalarawan ng interface

- `FlatMultiMap` at `ChainIter`: isang hash table na may multi-value row-linked list at chained iterator, na nagbibigay ng `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, at `release`
- `FlatGroupTable`: isang hash table na may siksik na group number, na nagbibigay ng `find`, `find_or_insert`, at `clear`
- `match_byte`: isang vector matching function para sa 16-byte control group
- `Error`: isang error enum para sa index overflow
