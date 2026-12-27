# ptr_mph

PtrHash-bibliotek til minimal perfekt hashing for statiske samlinger af unikke nøgler, med understøttelse af `no_std` og nul-kopi-lånede visninger, der bruger [eliasfano](https://crates.io/crates/eliasfano) til komprimering af overflow-ommapning, leverer byte-nøglehashning via [ihash](https://crates.io/crates/ihash) og accelererer batchvis hashblanding samt beregning af vejledende værdier med [fearless_simd](https://crates.io/crates/fearless_simd).

Velegnet til scenarier som ordbogsindeksering, statiske routingtabeller og read-only snapshotter af nøgle-værdi-data, hvor lavt hukommelsesforbrug og konstanttidssøgning er afgørende.

${ ./bench.md }

## Funktioner

- Anvender vejledende værdier med fast bredde og en 60/30-skævhedsstrategi for bindestilling, hvor store bins placeres først i kombination med begrænset cuckoo-fortrængning
- Overflow-pladser kodet som en monotont ikke-faldende sekvens med [eliasfano](https://crates.io/crates/eliasfano), hvilket understøtter nul-kopi-lånede forespørgsler
- Detekterer duplikerede hashes under opbygning og afviser inddata for at forhindre tavse konflikter
- Serialiseringsformatet indeholder et magisk tal og versionskontrol; under afkodning valideres headerfelter, længdebegrænsninger og ommapningsværdiernes domæne strengt
- Tilbyder `PtrMphRef`, som direkte låner de serialiserede bytes uden behov for yderligere hukommelsestildeling eller justeringskrav
- Ren og sikker Rust-implementering uden `unsafe`

## Brugsdemo

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Opbyg en minimal perfekt hashtabel ud fra en statisk samling af strengnøgler.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Valider, at hver nøgle unikt mappes til en plads i 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Brug SIMD til batchvis blanding af forespørgselsindekser.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Konstruer en nul-kopi-visning direkte fra de serialiserede bytes.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Grænsefladebeskrivelse

- `PtrMph`: En minimal perfekt hashtabel med ejerskab af den underliggende lagring, med metoderne `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` og `as_ref`
- `PtrMphRef`: En nul-kopi-read-only-visning baseret på serialiserede bytes eller en `PtrMph`, med metoderne `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` og `is_empty`
- `Error`: En fejltype, der returneres ved fejl under opbygning og afkodning, og som implementerer `Display` samt `core::error::Error`
