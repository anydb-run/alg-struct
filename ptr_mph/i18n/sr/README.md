# ptr_mph

PtrHash biblioteka minimalnog savršenog haširanja za statičke skupove jedinstvenih ključeva, podržava `no_std` i zero-copy pozajmljene prikaze, koristi [eliasfano](https://crates.io/crates/eliasfano) za kompresiju premapiranja preliva, pruža haširanje bajtnih ključeva putem [ihash](https://crates.io/crates/ihash) i ubrzava grupno mešanje haševa i računanje vodećih vrednosti pomoću [fearless_simd](https://crates.io/crates/fearless_simd).

Namenjena za scenarije sa niskim zauzimanjem memorije i konstantnim vremenom lokalizacije, kao što su rečnikovi indeksi, statičke table rutiranja i read-only ključ-valor snapshoti.

${ ./bench.md }

## Osobine

- Korišćenje fiksne širine vodećih vrednosti i 60/30 asimetrične strategije cepljenja, prioritetno smeštanje velikih koševa uz ograničeno cuckoo izbačanje
- Slotovi preliva kodirani su putem [eliasfano](https://crates.io/crates/eliasfano) u monotonostoporušajući niz, podržava zero-copy pozajmljena upitavanja
- Detekcija dupliranih haševa tokom gradnje i odbijanje ulaza, izbegavanje tihih konflikata
- Format serializacije sadrži magični broj i proveru verzije; faza dekodiranja strogo validira polja zaglavlja, granice dužine i domen vrednosti premapiranja
- Pruža `PtrMphRef` za direktno pozajmljivanje serializovanih bajtova, bez dodatnog dodeljivanja memorije i zahteva za poravnanjem
- Čista sigurna Rust implementacija, nula `unsafe`

## Primer korišćenja

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Građenje tabele minimalnog savršenog haširanja na osnovu statičkog skupa string ključeva.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Provera da se svaki ključ jedinstveno mapira na slot u opsegu 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Korišćenje SIMD grupnog mešanja za upitavanje indeksa.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Konstruisanje zero-copy prikaza direktno iz serializovanih bajtova.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Opis interfejsa

- `PtrMph`: Tabela minimalnog savršenog haširanja koja poseduje osnovnu memoriju, pruža `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: Zero-copy read-only prikaz na osnovu serializovanih bajtova ili `PtrMph`, pruža `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: Enum grešaka koji se vraća pri neuspehu gradnje i dekodiranja, implementira `Display` i `core::error::Error`
