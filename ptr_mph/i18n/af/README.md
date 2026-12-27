# ptr_mph

'n PtrHash-minimum-perfekte-hasbibliotek vir statiese unieke sleutelversamelings wat `no_std` en nul-kopie-lenbeskouings ondersteun, [eliasfano](https://crates.io/crates/eliasfano) gebruik om oorstroom-hermappings saam te trek, bytesleutelhashe via [ihash](https://crates.io/crates/ihash) verskaf, en met [fearless_simd](https://crates.io/crates/fearless_simd) groepshasemenging en leidwaardeberekening versnel.

Geskik vir woordeboekindekse, statiese roetebronne en lees-enigste sleutel-waarde-oomblikopnames waar lae geheueverbruik en konstante-tydnavraag gewens word.

${ ./bench.md }

## Kenmerke

- Vaste-breedte-leidwaardes en 'n 60/30-skew-bakstrategie word gebruik, met voorkeurplasing van groot bakke en begrensde koeëlvoël-uitdrywing
- Oorvulgleuwe word via [eliasfano](https://crates.io/crates/eliasfano) as 'n monotoon nie-afnemende reeks gekodeer, met ondersteuning vir nul-kopie-leenopvrae
- Tydens die boufase word dubbele hashwaardes opgespoor en die invoer geweier om stiltekonflikte te voorkom
- Die serialiseringsformaat bevat 'n magiegetal en weergawe-verifikasie; die dekoderingsfase valideer streng kopvelde, lengtegrense en hertuigingswaardegebiede
- Verskaf `PtrMphRef` om geserialiseerde grepe direk te leen, sonder bykomende geheueallokasie of uitlyningvereistes
- Suiwer veilige Rust-implementering, nul `unsafe`

## Gebruiksdemonstrasie

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Bou 'n minimale perfekte hash-tabel op grond van 'n versameling statiese string-sleutels.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifieer dat elke sleutel uniek op 'n gleuf binne 0..len afbeeld.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Gebruik SIMD vir groefgemengde navraagindeksering.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Konstrueer 'n nul-kopie-aansig direk uit geserialiseerde grepe.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Koppelvlakbeskrywing

- `PtrMph`: 'n minimale perfekte hash-tabel wat die onderliggende berging besit, wat `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` verskaf
- `PtrMphRef`: 'n nul-kopie-slees-aansig gebaseer op geserialiseerde grepe of `PtrMph`, wat `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` verskaf
- `Error`: 'n fout-opsomming wat teruggegee word wanneer bou- of dekoderingspogings misluk, wat `Display` en `core::error::Error` implementeer
