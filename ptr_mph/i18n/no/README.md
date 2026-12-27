# ptr_mph

PtrHash er et minimalt perfekt hashing-bibliotek for statiske samlinger av unike nøkler, med støtte for `no_std` og nullkopierte lånte visninger. Det bruker [eliasfano](https://crates.io/crates/eliasfano) for kompresjon av overflyt-remapping, tilbyr byte-nøkkel-hashing via [ihash](https://crates.io/crates/ihash) og akselererer batchvis hashingblanding og beregning av veiledningsverdier med [fearless_simd](https://crates.io/crates/fearless_simd).

Egnet for scenarier som ordbokindekser, statiske rutetabeller og bare-les-nøkkel-verdi-snapshot der lavt minneforbruk og konstant tidslokaliserer er viktig.

${ ./bench.md }

## Funksjoner

- Bruker veiledningsverdier med fast bredde og en 60/30-skjev bucket-strategi, der store bucker plasseres først og ledsages av begrenset cuckoo-utdriving.
- Overflytsslot kodes med [eliasfano](https://crates.io/crates/eliasfano) som en monotont ikke-avtakende sekvens og støtter nullkopierte lånte spørringer.
- Oppdagelse av dupliserte hasher ved bygging avviser inndata for å unngå stille konflikter.
- Serialiseringsformatet inneholder et magisk tall og versjonskontroll; ved avkoding valideres hodefelt, lengdegrenser og remappingsverdiområder strengt.
- Tilbyr `PtrMphRef` for direkte låning av serialiserte bytes, uten behov for ekstra minnetildeling eller justeringskrav.
- Ren sikker Rust-implementasjon, ingen `unsafe`.

## Brukseksempel

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Bygging av en minimal perfekt hashtabell basert på en statisk samling strengnøkler.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifiser at hver nøkkel mappes unikt til en slot i 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Bruk SIMD for batchvis blanding av spørringsindekser.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Konstruer en nullkopiert visning direkte fra serialiserte bytes.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Grensesnittbeskrivelse

- `PtrMph`: Minimal perfekt hashtabell som eier den underliggende lagringen. Tilbyr `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` og `as_ref`.
- `PtrMphRef`: Nullkopiert bare-les-visning basert på serialiserte bytes eller en `PtrMph`. Tilbyr `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` og `is_empty`.
- `Error`: En feilenummerering som returneres ved mislykket bygging og avkoding, og som implementerer `Display` og `core::error::Error`
