# prefix_block

Libër i kodimit dhe dekodimit të blloqeve të renditura me rritje prefiksale nga pikat e rikërcimit deterministike, që mbështet `no_std` dhe pamje huazimi pa kopjim.

Përdor [eliasfano](https://crates.io/crates/eliasfano) për të indeksuar në mënyrë kompakte zhvendosjet në bait të pikave të rikërcimit dhe [fearless_simd](https://crates.io/crates/fearless_simd) për të llogaritur në mënyrë vektoriale gjatësinë e prefiksit të përbashkët të çelësave fqinjë; i përshtatshëm për blloqet e të dhënave SST dhe blloqet kompakte të metadëta të objekteve.

${ ./bench.md }

## Karakteristikat

- Kërkon rreptësisht që çelësat e shkruar të jenë rritës sipas rendit të baitëve; refuzon çelësat e dyfishtë ose të çrregullt.
- Ruante çelësin e plotë dhe shtojcën e rritjes prefiksale sipas intervalit të rikërcimit, duke kombinuar kodimin e numrave me gjatësi të ndryshueshme për të zvogëluar barrën e prefikseve të përsëritura.
- Përdor kodimin Elias-Fano për zhvendosjet në bait të pikave të rikërcimit; gjatë dekodimit, vendosja bëhet me kërkim binar përmes pamjeve pa kopjim.
- Përmban në fund një numër magjik, version, shenja të rezervuara dhe verifikim të gjatësisë; për hyrje të shkurtuara, të dëmtuara ose me skemë të pavlefshme kthen gabim pa shkaktuar rrëzim.
- `get` kryen kërkim pa alokim në grumbull dhe kthen feli me vlera të huazuara; ofron tregues dydrejtimësh për shqyrtim në rend të natyrshëm ose të përmbysur.
- Implementim i plotë me Rust të sigurt, pa asnjë `unsafe`.

## Shembull përdorimi

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Shkruani çelësat e objekteve me shumë qira, të rritur rreptësisht sipas rendit të baitëve.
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

  // Verifikoni pa kopjim dhe kryeni kërkim pikësor.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lokalizoni çelësin e parë që është më i madh ose i barabartë me objektivin dhe shqyrtoni përpara.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Përshkrimi i ndërfaqes

- `DEFAULT_RESTART_INTERVAL`: konstantja parazgjedhur e intervalit të pikave të rikërcimit.
- `BlockBuilder`: ndërtues i blloqeve; ofron `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` dhe `finish_into`.
- `BlockRef`: pamje vetëm-për-lexim pa kopjim, e bazuar në baitet e serializuara; ofron `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` dhe `iter`.
- `Cursor`: tregues dydrejtimësh; ofron `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` dhe `seek_to_last`.
- `common_prefix_len`: llogarit gjatësinë e prefiksit më të gjatë të përbashkët ndërmjet dy felish me baitë, duke përdorur udhëzime vektoriale.
- `Error`: numërim i gabimeve që kthehet kur dështon ndërtimi ose verifikimi; implementon `Display` dhe `core::error::Error`.
