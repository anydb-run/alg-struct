# ptr_mph

PtrHash, ett minimalt perfekt hashbibliotek för statiska samlingar av unika nycklar, stöder `no_std` och nollkopierade lånevyer, komprimerar överflödande ommapningar med [eliasfano](https://crates.io/crates/eliasfano), tillhandahåller byte-nyckelhashning via [ihash](https://crates.io/crates/ihash) och accelererar batchvis hashblandning samt beräkning av vägledande värden med [fearless_simd](https://crates.io/crates/fearless_simd).

Lämpligt för scenarier som ordboksindex, statiska rutningstabeller och skrivskyddade nyckel-värde-ögonblicksbilder, där låg minnesanvändning och konstant uppslagstid är prioriterat.

${ ./bench.md }

## Funktioner

- Använder vägledande värden med fast bredd och en 60/30-snedfördelad bucket-strategi, där stora buckets placeras först i kombination med begränsad cuckoo-utdrivning
- Överflödande platser kodas med [eliasfano](https://crates.io/crates/eliasfano) som en monotont icke-avtagande sekvens, med stöd för nollkopierade låneförfrågningar
- Under byggprocessen upptäcks och avvisas duplicerade hashvärden för att undvika tysta konflikter
- Serialiseringsformatet innehåller en magisk siffra och versionskontroll; vid avkodning valideras huvudfält, längdbegränsningar och ommapningens värdeintervall strikt
- Tillhandahåller `PtrMphRef` för att direkt låna serialiserade bytes utan extra minnesallokering eller justeringskrav
- Ren säker Rust-implementation, noll `unsafe`

## Användningsexempel

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Bygg ett minimalt perfekt hashtabell baserat på en statisk samling strängnycklar.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifiera att varje nyckel mappas unikt till en plats i intervallet 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Använd SIMD för batchvis blandning av uppslagsindex.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Skapa en nollkopierad vy direkt från serialiserade bytes.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Gränssnittsbeskrivning

- `PtrMph`: Ett minimalt perfekt hashtabell som äger den underliggande lagringen, tillhandahåller `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` och `as_ref`
- `PtrMphRef`: En nollkopierad skrivskyddad vy baserad på serialiserade bytes eller en `PtrMph`, tillhandahåller `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` och `is_empty`
- `Error`: En feluppräkning som returneras vid misslyckad byggning eller avkodning, implementerar `Display` samt `core::error::Error`
