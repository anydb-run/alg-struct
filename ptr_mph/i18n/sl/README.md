# ptr_mph

Knjižnica minimalnega popolnega hasa PtrHash za statičen edinstven sklop ključev, ki podpira `no_std` in posojene pogled z ničelno kopiranjem, uporablja [eliasfano](https://crates.io/crates/eliasfano) za stiskanje preslikav preliva, zagotavlja hasiranje bajtnih ključev prek [ihash](https://crates.io/crates/ihash) in z [fearless_simd](https://crates.io/crates/fearless_simd) pospešuje mešanje hasov v lotu ter izračun govednih vrednosti.

Primerno za scenarije z nizko porabo pomnilnika in poljem konstantnega časa, npr. indekse slovarjev, statične maršrutne tabele in samo za branje posnetke ključ–vrednost.

${ ./bench.md }

## Značilnosti

- Uporablja govedne vrednosti s fiksno širino in strategijo poševnega ločevanja v košarice 60/30, kjer se večje košarice razporedijo s prednostjo, dopolnjeno z omejenim izseljevanjem po principu škrjanca
- Predeli za preliv so prek [eliasfano](https://crates.io/crates/eliasfano) kodirani v monono nepadajoče zaporedje, kar omogoča posojene povpraševanje z ničelno kopiranjem
- V fazi gradnje se zazna podvojeni hasi in zavrne vhod, s čimer se izognemo tihih konflikt
- Serijski format vključuje čarobno število in preverjanje različice, v fazi dekodiranja pa se strogo preverjajo polja glave, mejni dolžine in vrednostno območje preslikav
- Ponuja `PtrMphRef` za neposredno posojanje serializiranih bajtov, brez dodatnega dodeljevanja pomnilnika in zahtev poravnave
- Čisto varna implementacija v Rustu, brez `unsafe`

## Prikaz uporabe

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Gradnja minimalnega popolnega hasa na podlagi statičnega sklopa nizov ključev.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Preverjanje, da se vsak ključ edinstveno preslika v predel znotraj 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Uporaba SIMD za mešanje poiskov indeksa v lotu.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Neposredna gradnja pogleda z ničelno kopiranjem iz serializiranih bajtov.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Opis vmesnika

- `PtrMph`: minimalen popoln has kot lastnik osnovnega skladišča, ponuja `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: pogled samo za branje z ničelno kopiranjem na podlagi serializiranih bajtov ali `PtrMph`, ponuja `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: nalogovna tip napak, vrnjena pri neuspešni gradnji ali dekodiranju, implementira `Display` in `core::error::Error`
