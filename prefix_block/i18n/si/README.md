# prefix_block

නිශ්චිත ප්‍රතිආරම්භක-ලක්ෂ්‍ය, පූර්වපද-වර්ධන-ක්‍රමානුකූල බ්ලොක් කේතන-විකේතන පුස්තකාලයක්; `no_std` සහ ශුන්‍ය-පිටපත් ණය-දෘෂ්ටි ආධාරක.

[eliasfano](https://crates.io/crates/eliasfano) භාවිතයෙන් ප්‍රතිආරම්භක-ලක්ෂ්‍ය බයිට් ඉස්පැව් සංක්ෂිප්තව දර්ශනය කරයි; [fearless_simd](https://crates.io/crates/fearless_simd) භාවිතයෙන් අසල්වැසි යතුරු වල පොදු පූර්වපද දිග වෙක්ටර-ගණනය කරයි; SST දත්ත-බ්ලොක් සහ සංක්ෂිප්ත භාණ්ඩ-මෙටාදත්ත බ්ලොක් සඳහා සුදුසුයි.

${ ./bench.md }

## විශේෂාංග

- ලියන යතුරු බයිට්-ක්‍රමය අනුව නිරන්තරයෙන් වැඩි වීම අනිවාර්යයි; පුනරාවර්තිත හෝ අක්‍රමානුකූල යතුරු ප්‍රතික්ෂේපයි
- ප්‍රතිආරම්භක-අන්තරාලය අනුව සම්පූර්ණ යතුරු සහ පූර්වපද-වර්ධන ප්‍රත්‍යාය ගබඩා කරයි; විචල්‍ය-දිග පූර්ණාංක කේතනය සමඟ පුනරාවර්තිත පූර්වපද වියදම් අඩු කරයි
- Elias-Fano කේතනයෙන් ප්‍රතිආරම්භක-ලක්ෂ්‍ය බයිට් ඉස්පැව් කේතනය කරයි; විකේතක ශුන්‍ය-පිටපත් දෘෂ්ටියකින් ද්විමය-සෙවීමෙන් ස්ථානගත කරයි
- අග-කොටසේ මැජික්-අංකය, අනුවාදය, වෙන්-කර-තැබූ සංඥා සහ දිග-පරීක්ෂාව ඇත; කපා-දැමුණු, හානි-වූ හෝ අවৈධ-සැකැස්ම ඇතුළත් විට කඩා-වැටීමක් නොව දෝෂයක් ආපසු දක්වයි
- `get` කූප-අවකාශයකින් තොරව සොයයි සහ ණය-වටිනාකම් කපුරක් ආපසු දක්වයි; අනුක්‍රමික සහ ප්‍රතිලෝම සංචරණය සඳහා ද්වි-දිශා ධාවකයක් සපයයි
- පූර්ණ ආරක්ෂිත Rust ක්‍රියාන්විතය; `unsafe` ශුන්‍ය

## භාවිතා-දැක්වීම

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // බයිට්-ක්‍රමය අනුව නිරන්තරයෙන් වැඩි බහු-බැලියේ-පාලක භාණ්ඩ-යතුරු ලියන්න.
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

  // ශුන්‍ය-පිටපත් පරීක්ෂාව සහ ලක්ෂ්‍ය-සෙවීම සිදු කරන්න.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // ඉලක්කයට වඩා විශාල හෝ සමාන පළමු යතුරු ස්ථානගත කර පසුපසට සංචරණය කරන්න.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## අතුරු-මුහුණත-විස්තර

- `DEFAULT_RESTART_INTERVAL`: පෙර-නිමි ප්‍රතිආරම්භක-අන්තරාල නියතය
- `BlockBuilder`: බ්ලොක්-නිර්මාතෘය; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` සපයයි
- `BlockRef`: සීරි-කළ බයිට් මත පදනම් ශුන්‍ය-පිටපත් කියවීම-මිනිමා දෘෂ්ටිය; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` සපයයි
- `Cursor`: ද්වි-දිශා ධාවකය; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` සපයයි
- `common_prefix_len`: වෙක්ටර්-උපදෙස් මත පදනම්ව බයිට්-කපුර දෙකක ඉහළම පොදු-පූර්වපද දිග ගණනය කරයි
- `Error`: නිර්මාණය හෝ පරීක්ෂාව අසාර්ථක වූ විට ආපසු දක්වන දෝෂ-ගණනය; `Display` සහ `core::error::Error` ක්‍රියාන්විත කරයි
