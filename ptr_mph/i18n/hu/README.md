# ptr_mph

Statikus, egyedi kulcsok halmazaihoz szánt PtrHash minimális tökéletes hash-könyvtár, amely támogatja a `no_std` környezetet és a nullaköltségű kölcsönzött nézeteket. Az [eliasfano](https://crates.io/crates/eliasfano) tömöríti a túlcsordulási átrendezéseket, az [ihash](https://crates.io/crates/ihash) biztosítja a bájtkulcsok hashelését, a [fearless_simd](https://crates.io/crates/fearless_simd) pedig felgyorsítja a tömeges hash-keverést és a vezetésiérték-számítást.

Alacsony memóriaigényt és konstans idejű helymeghatározást igénylő szcenáriókban alkalmazható, például szótárindexek, statikus útválasztási táblázatok vagy csak olvasható kulcs-érték pillanatképek esetében.

${ ./bench.md }

## Jellemzők

- Fix szélességű vezetésiértékeket és 60/30-as ferde osztályozási stratégiát alkalmaz: a nagyobb osztályok kapnak előnyt elhelyezéskor, korlátozott kakukkfüles eltávolítással kiegészítve.
- A túlcsordulási helyeket az [eliasfano](https://crates.io/crates/eliasfano) monoton nem csökkenő sorozatként kódolja, nullaköltségű kölcsönzött lekérdezéseket támogatva.
- Az építési fázisban az ismétlődő hash-eket azonnal felismeri és elutasítja, megelőzve a néma ütközéseket.
- A sorozatosítási formátum mágikus számot és verzióellenőrzést tartalmaz; a dekódolás során szigorúan ellenőrzi a fejlécmezőket, a hosszhatárokat és az átrendezési értéktartományokat.
- A `PtrMphRef` közvetlenül kölcsönzi a sorozatosított bájtokat, további memóriaallokáció és igazítási követelmény nélkül.
- Kizárólag biztonságos Rust-megvalósítás, nulla `unsafe` blokkal.

## Használati példa

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Minimális tökéletes hash-táblázat létrehozása statikus karakterlánc-kulcsok halmazából.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Ellenőrzés, hogy minden kulcs egyértelműen a 0..len tartományba tartozó helyhez legyen rendelve.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Tömeges keverés SIMD segítségével a lekérdezési indexekhez.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Nullaköltségű nézet létrehozása közvetlenül a sorozatosított bájtokból.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Felületi ismertető

- `PtrMph`: az alatta lévő tárolást birtokló minimális tökéletes hash-táblázat, amely a következő metódusokat biztosítja: `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`.
- `PtrMphRef`: nullaköltségű, csak olvasható nézet sorozatosított bájtok vagy `PtrMph` alapján, a következő metódusokkal: `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`.
- `Error`: az építési vagy dekódolási hibák esetén visszaadott hibaenum, amely megvalósítja a `Display` és a `core::error::Error` traitet.
