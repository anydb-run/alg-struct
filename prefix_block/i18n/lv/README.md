# prefix_block

Deterministiska restarta punktu prefiksu inkrementālā sakārtotā bloku kodēšanas un dekodēšanas bibliotēka, kas atbalsta `no_std` un nulles kopēšanas aizņēmuma skatījumus.

Izmanto [eliasfano](https://crates.io/crates/eliasfano), lai kompakti indeksētu restarta punktu baitu pārbīdes, un [fearless_simd](https://crates.io/crates/fearless_simd), lai ar vektorizāciju aprēķinātu kaimiņu atslēgu kopīgo prefiksu garumu; piemērota SST datu blokiem un kompaktiem objektu metadatu blokiem.

${ ./bench.md }

## Iespējas

- Stingri prasīts, lai ierakstītās atslēgas augtu pēc baitu kārtības; atkārtotas vai nekārtotas atslēgas tiek noraidītas
- Glabā pilnas atslēgas un prefiksu inkrementālos sufiksus restarta intervālos, kombinējot ar mainīgā garuma veselo skaitļu kodēšanu, lai samazinātu atkārtotu prefiksu izmaksas
- Izmanto Elias-Fano kodējumu restarta punktu baitu pārbīdēm; dekodēšanas pusē ar nulles kopēšanas skatījumu tiek veikta binārā meklēšana
- Beigās ietver burvju skaitli, versiju, rezervētus karogus un garuma pārbaudi; saīsināta, bojāta vai nederīga izkārtojuma ievade atgriež kļūdu, neizraisot avāriju
- `get` veic meklēšanu bez kaudzes allokācijas un atgriež aizņēmuma vērtības šķēlumu; nodrošina divvirzienu kursoru secīgai un apgrieztai iterācijai
- Pilnīgi droša Rust implementācija bez `unsafe`

## Lietošanas piemērs

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Ieraksta vairāku īresnieku objektu atslēgas, kas stingri aug pēc baitu kārtības.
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

  // Veic nulles kopēšanas validāciju un punktveida meklēšanu.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Atrod pirmo atslēgu, kas ir lielāka vai vienāda ar mērķi, un turpina iterāciju uz priekšu.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Saskarnes apraksts

- `DEFAULT_RESTART_INTERVAL` — noklusējuma restarta punktu intervāla konstante
- `BlockBuilder` — bloka veidotājs, kas nodrošina `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef` — uz serializētiem baitiem balstīts nulles kopēšanas tikai-uzlasīšanas skatījums, kas nodrošina `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor` — divvirzienu kursors, kas nodrošina `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len` — ar vektoru instrukcijām aprēķina divu baitu šķēlumu ilgāko kopīgo prefiksu
- `Error` — kļūdu enumerācija, kas tiek atgriezta veidošanas vai validācijas kļūdu gadījumā; īsteno `Display` un `core::error::Error`
