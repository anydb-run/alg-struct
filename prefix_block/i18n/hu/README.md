# prefix_block

Determinisztikus újraindítási pontok prefix-incrementális rendezett blokkjainak kódolási és dekódolási könyvtára, amely támogatja a `no_std` környezetet, valamint a nullaköltésű, kölcsönzött nézeteket.

Az [eliasfano](https://crates.io/crates/eliasfano) segítségével tömören indexeli az újraindítási pontok bájtbeli eltolásait, az [fearless_simd](https://crates.io/crates/fearless_simd) segítségével pedig vektorosan számítja ki a szomszédos kulcsok közös prefixének hosszát; SST-adatblokkokhoz és tömörített objektum-metadatablokkokhoz egyaránt alkalmas.

${ ./bench.md }

## Jellemzők

- Szigorúan megköveteli, hogy a beírt kulcsok bájtrendben szigorúan növekvők legyenek; a duplikált vagy rendezetlen kulcsokat elutasítja.
- Az újraindítási intervallumonként tárolja a teljes kulcsokat, valamint a prefix-incrementális utótagokat; a változó hosszúságú egészszám-kódolással csökkenti az ismétlődő prefixek terhelését.
- Elias-Fano-kódolást használ az újraindítási pontok bájtbeli eltolásainak kódolására; a dekódoló fél nullaköltésű nézeten keresztül bináris kereséssel határozza meg a pozíciót.
- A végén mágikus számot, verziót, fenntartott jelzőket és hosszellenőrzést tartalmaz; a csonkolt, sérült vagy érvénytelen elrendezésű bemenet esetén hibát ad vissza összeomlás nélkül.
- A `get` halmozás nélküli keresést végez, és kölcsönzött értékszeletet ad vissza; kétpólusú kurzort biztosít a soros és visszafelé irányú iterációhoz.
- Teljesen biztonságos Rust-megvalósítás, egyetlen `unsafe` használata nélkül.

## Használati példa

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Több bérlős objektumkulcsok beírása a bájtrend szerint szigorúan növekvő sorrendben.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Nullaköltésű ellenőrzés és pontszerű lekérdezés végrehajtása.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Meghatározás a célnál először álló vagy azt meghaladó kulcsra, majd hátrafelé történő iteráció.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Felületi ismertető

- `DEFAULT_RESTART_INTERVAL`: Az újraindítási pontok alapértelmezett intervallumát meghatározó konstans.
- `BlockBuilder`: Blokkkonstruátor, amely a következő módszereket biztosítja: `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`.
- `BlockRef`: A serializált bájtokra épülő, nullaköltésű, csak olvasható nézet, amely a következő módszereket biztosítja: `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`.
- `Cursor`: Kétpólusú kurzor, amely a következő módszereket biztosítja: `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`.
- `common_prefix_len`: Vektorutasításokkal kiszámítja két bájt-szelet leghosszabb közös prefixének hosszát.
- `Error`: A konstrukciós és ellenőrzési hibák esetén visszaadott hibaenum, amely megvalósítja a `Display` és a `core::error::Error` traitet.
