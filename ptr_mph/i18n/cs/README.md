# ptr_mph

Knihovna minimálního perfektního hasování PtrHash pro statické množiny jedinečných klíčů, podporující `no_std` a nulkopírovací půjčená zobrazení; k kompresi přetečení a přemapování využívá [eliasfano](https://crates.io/crates/eliasfano), hasování bajtových klíčů zajišťuje [ihash](https://crates.io/crates/ihash) a hromadné míchání hasů i výpočet výchozích hodnot urychluje [fearless_simd](https://crates.io/crates/fearless_simd).

Vhodná pro scénáře, jako jsou slovníkové indexy, statické směrovací tabulky nebo jen pro čtení snímky klíč-hodnota, které vyžadují nízkou paměťovou náročnost a lokalizaci s konstantní dobou.

${ ./bench.md }

## Vlastnosti

- Používá výchozí hodnoty pevné šířky a strategii nerovnoměrných košů 60/30, přičemž velké koše se umisťují jako první a doplňují se omezeným vyháněním cuckoo
- Přetékající pozice jsou pomocí [eliasfano](https://crates.io/crates/eliasfano) kódovány jako monotónně nerostoucí posloupnost, což umožňuje nulkopírovací půjčené dotazy
- Během sestavování detekuje duplicitní hasování a vstup odmítne, čímž se zabrání tichým kolizím
- Formát serializace obsahuje magické číslo a ověření verze; při dekódování se přísně ověřují pole hlavičky, hranice délky i rozsah přemapovaných hodnot
- Poskytuje `PtrMphRef` pro přímé půjčení serializovaných bajtů, bez nutnosti přidělit další paměť ani dodržet požadavky na zarovnání
- Čistá bezpečná implementace v Rustu, bez jediného `unsafe`

## Ukázka použití

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Sestavte tabulku minimálního perfektního hasování ze statické množiny řetězcových klíčů.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Ověřte, že každý klíč je jedinečně mapován na pozici v rozmezí 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Pomocí SIMD hromadně promíchejte indexy dotazů.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Sestavte nulkopírovací zobrazení přímo ze serializovaných bajtů.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Popis rozhraní

- `PtrMph`: Tabulka minimálního perfektního hasování spravující základní úložiště; poskytuje `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` a `as_ref`
- `PtrMphRef`: Nulkopírovací zobrazení jen pro čtení založené na serializovaných bajtech nebo `PtrMph`; poskytuje `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` a `is_empty`
- `Error`: Výčet chyb vracený při selhání sestavování nebo dekódování; implementuje `Display` a `core::error::Error`
