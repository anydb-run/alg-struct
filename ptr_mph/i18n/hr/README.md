# ptr_mph

PtrHash je biblioteka minimalnog savršenog hasiranja za statične skupove jedinstvenih ključeva; podržava `no_std` i prikaze posuđene bez kopiranja, koristi [eliasfano](https://crates.io/crates/eliasfano) za komprimiranje preslikavanja preljeva, putem [ihash](https://crates.io/crates/ihash) nudi hasiranje ključeva bajtova, a uz pomoć [fearless_simd](https://crates.io/crates/fearless_simd) ubrzava skupno miješanje hasheva i izračun vodećih vrijednosti.

Prikladno za indekse rječnika, statičke tablice usmjeravanja, snimke ključ-vrijednost samo za čitanje i slične scenarije koji teže malom memorijskom otisku i pronalaženju u konstantnom vremenu.

${ ./bench.md }

## Značajke

- Koristi vodeće vrijednosti fiksne širine i strategiju neravnomjerne podjele na kante 60/30; velike kante postavljaju se prve uz ograničeno izbacivanje kukavicom
- Pretične ćelije kodiraju se pomoću [eliasfano](https://crates.io/crates/eliasfano) u monotono neopadajući niz, uz podršku upitima posudbom bez kopiranja
- Tijekom izgradnje otkriva duplicirane hasheve i odbija ulaz kako bi izbjegao tihe sukobe
- Format serijalizacije uključuje magični broj i provjeru verzije; faza dekodiranja strogo provjerava polja zaglavlja, granice duljine i raspon vrijednosti preslikavanja
- Pruža `PtrMphRef` koji izravno posuđuje serijalizirane bajtove, bez dodatne alokacije memorije i zahtjeva za poravnanje
- Implementacija u čistom sigurnom Rustu, bez `unsafe`

## Prikaz upotrebe

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Izgradnja tablice minimalnog savršenog hasiranja na temelju statičkog skupa ključeva u obliku nizova znakova.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Provjera da se svaki ključ jedinstveno preslikava u ćeliju unutar 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Korištenje SIMD-a za skupno miješanje i upite indeksa.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Izravna izgradnja prikaza bez kopiranja iz serijaliziranih bajtova.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Opis sučelja

- `PtrMph`: tablica minimalnog savršenog hasiranja koja posjeduje temeljnu pohranu, pruža `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: prikaz samo za čitanje bez kopiranja na temelju serijaliziranih bajtova ili `PtrMph`, pruža `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: enumeracija pogrešaka koja se vraća pri neuspjehu izgradnje i dekodiranja, implementira `Display` i `core::error::Error`
