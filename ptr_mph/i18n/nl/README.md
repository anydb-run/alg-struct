# ptr_mph

Een minimal perfect hash-bibliotheek voor statische, unieke sleutelverzamelingen, met ondersteuning voor `no_std` en zero-copy leenzicht, gecomprimeerde overloop-herschikking via [eliasfano](https://crates.io/crates/eliasfano), bytesleutelhashing via [ihash](https://crates.io/crates/ihash), en versnelde batch-hashmenging en bootstrap-waardeberekening via [fearless_simd](https://crates.io/crates/fearless_simd).

Geschikt voor scenarios waarin laag geheugengebruik en constante-tijd opzoektijd centraal staan, zoals woordenboekindexen, statische route-tabellen en read-only sleutel-waarde-snapshots.

${ ./bench.md }

## Eigenschappen

- Vaste-breedte bootstrap-waarden met een 60/30-geskewde bucketstrategie, waarbij grote buckets prioriteit krijgen en er begrenste cuckoo-evictie wordt toegepast
- Overloophokjes worden via [eliasfano](https://crates.io/crates/eliasfano) gecodeerd als monotoon niet-dalende sequenties, met ondersteuning voor zero-copy leenzicht-queries
- Detectie van duplicaat-hashen tijdens de buildfase met afwijzing van de invoer, om stille conflicten te voorkomen
- Het serialisatieformaat bevat een magisch getal en versievalidatie; in de decodeerfase worden hoofdvelden, lengtegrenzen en het bereik van herschikkingswaarden strikt geverifieerd
- Biedt `PtrMphRef` om geserialiseerde bytes direct te lenen, zonder extra geheugentoewijzing of uitlijverequisieten
- Puur veilige Rust-implementatie, zonder `unsafe`

## Gebruiksdemonstratie

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Bouw een minimal perfect hash-tabel op basis van een statische stringsleutelverzameling.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifieer dat elke sleutel uniek is afgebeeld op een slot binnen 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Gebruik SIMD batch-menging voor index-opzoeken.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Construeer een zero-copy leenzicht direct uit geserialiseerde bytes.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Interfacebeschrijving

- `PtrMph`: minimal perfect hash-tabel met eigen onderliggende opslag, biedt `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: zero-copy read-only leenzicht gebaseerd op geserialiseerde bytes of `PtrMph`, biedt `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: foutenum dat wordt geretourneerd bij build- of decodeerfouten, implementeert `Display` en `core::error::Error`
