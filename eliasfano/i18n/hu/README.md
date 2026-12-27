# eliasfano

Kompakt Elias-Fano-kódoló- és -dekódolókönyvtár monoton nem csökkenő `u64`-sorozatokhoz, `no_std` támogatással és nullaköltésű kölcsönzött nézetekkel, a [fearless_simd](https://crates.io/crates/fearless_simd) segítségével gyorsítva a magas és alacsony bitek tömeges szétválasztását és visszaállítását.

Alkalmas olyan helyigény szempontjából érzékeny, rendezett egészszám-sorozatok kezelésére, mint az SST-blokkek eltolásindexe és az inverz listák.

${ ./bench.md }

## Jellemzők

- Bitkomakt alacsony rendű bitmátrix és unér kódolású magas rendű bitkép kombinált tárolása, helyigény közelít az információs elméleti alsó korláthoz
- Rendszeres mintavételezéssel készített `select1`-indexek, amelyek állandó idejű véletlen hozzáférést és gyors utódkeresést tesznek lehetővé
- A sorozatosítási formátum mágikus számot és verzióellenőrzést tartalmaz; a dekódolási fázis szigorúan ellenőrzi a hosszúságot, a kitöltőbiteket, a mintavételi indexeket, a túlcsordulási határokat és a monotonitást
- Az `EliasFanoRef` közvetlenül kölcsönzi a sorozatosított biteket, további memóriaallokáció és igazítási követelmény nélkül
- Teljesen biztonságos Rust-megvalósítás, `unsafe` kód nélkül

## Használati példa

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Monoton nem csökkenő eltolássorozat létrehozása, például SST-blokkezések vagy inverz listák.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Véletlen hozzáférés és utódkeresés.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Tömeges véletlen hozzáférés.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Nullaköltésű nézet létrehozása közvetlenül a sorozatosított bitekből.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Felületi ismertető

- `EliasFano`: az alapvető tárolást kezelő kódoló- és dekódolóstruktúra; a következő módszereket biztosítja: `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: a sorozatosított biteken vagy egy `EliasFano` példányon alapuló nullaköltésű, csak olvasható nézet; a következő módszereket biztosítja: `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: az összes értéket sorrendben végigjáró iterátor; megvalósítja az `Iterator` és az `ExactSizeIterator` traitet
- `Error`: a kódolási vagy ellenőrzési hiba esetén visszaadott hibatípus; megvalósítja a `Display` és a `core::error::Error` traitet
