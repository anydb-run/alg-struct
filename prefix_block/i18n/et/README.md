# prefix_block

Deterministliku taaskäivituspunktidega eesliite-inkrementaalse järjestatud plokkide kodeerimis- ja dekodeerimisraamatukogu, mis toetab `no_std`-i ja nullkoopia laenatud vaateid.

Kasutab [eliasfano](https://crates.io/crates/eliasfano) taaskäivituspunktide baitnihete kompaktseks indekseerimiseks ja [fearless_simd](https://crates.io/crates/fearless_simd) külgnevate võtmete ühise eesliite pikkuse vektoriseeritud arvutamiseks; sobib SST-andmeplokkidele ja kompaktsete objektide metaandmeplokkidele.

${ ./bench.md }

## Omadused

- Nõuab rangelt, et kirjutatavad võtmed oleksid baitide järgi kasvavas järjekorras; korduvad või järjestamata võtmed lükatakse tagasi.
- Salvestab iga taaskäivitusintervalli jooksul täieliku võtme ja eesliite inkrementaalse lõpposa, vähendades korduvate eesliitete kulu muutuvpikkuse täisarvukodeeringuga.
- Kasutab Elias-Fano kodeeringut taaskäivituspunktide baitnihete esitamiseks; dekodeerija lokaliseerib positsiooni binaarotsinguga nullkoopia vaate kaudu.
- Lõpus on magic number, versioon, reserveeritud lipud ja pikkuse kontroll; kärbitud, rikutud või ebaseadusliku paigutusega sisendi korral tagastatakse viga, ilma et see põhjustaks krähi.
- `get` teostab mälueralduseta otsingu ja tagastab laenatud väärtuse lõigu; kahesuunaline kursor toetab järjestikust ja tagurpidist läbikäimist.
- Puhast ja turvaline Rust-i rakendus, ilma ühegi `unsafe`-ga.

## Kasutusnäide

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Kirjutage baitide järgi rangelt kasvavas järjekorras mitme üürniku objektide võtmeid.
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

  // Kontrollige nullkoopia abil ja teostage punktiotsing.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Leidke esimene sihtmärgist suurem või sellega võrdne võti ning liikuge edasi.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Liidesed

- `DEFAULT_RESTART_INTERVAL`: taaskäivituspunktide vaikimisi intervalli konstant
- `BlockBuilder`: ploki koostaja, pakub meetodeid `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` ja `finish_into`
- `BlockRef`: seeritud baitidel põhinev nullkoopia ainultlugemisvaade, pakub meetodeid `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` ja `iter`
- `Cursor`: kahesuunaline kursor, pakub meetodeid `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` ja `seek_to_last`
- `common_prefix_len`: arvutab vektorjuhiste abil kahe baitilõigu kõige pikema ühise eesliite pikkuse
- `Error`: koostamise ja kontrolli ebaõnnestumiste korral tagastatav veaenum, rakendab `Display` ja `core::error::Error`
