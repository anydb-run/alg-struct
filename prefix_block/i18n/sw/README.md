# prefix_block

Maktaba imara ya kuingiza na kutolea blokulu zilizopangwa kwa mabadiliko ya kiufungo cha kuanza, ikiunga na `no_std` na mandhari ya kukopa bila kugawanya.

Inatumia [eliasfano](https://crates.io/crates/eliasfano) kurekebisha kwa nyenzo imara mabadiliko ya pointi za kuanzisha upya, na [fearless_simd](https://crates.io/crates/fearless_simd) kukokotoa kwa vekta urefu wa kielelezo cha pamo cha vifuatito vikiwazi, inafaa kwa blokulu za data za SST na blokulu za metadata ya vitu vilivyoimbwa.

${ ./bench.md }

## Sifa

- Inahitaji kwa makinzani vifuatito vinavyoweza kuandikwa kwa kuongezeka kwa makini kulingana na mpangilio wa mitambo, na ikikataa vifuatito vilivioteka au vilivyopangwa kwa urahisi
- Inahifadhi vifuatito kamili na mabadiliko ya mwisho ya kielelezo kulingana na nafasi ya kuanzisha upya, ikijumuisha uandishi wa nambari zenye urefu tofauti kupunguza gharama za kielelezo kilichoteka
- Inatumia uandishi wa Elias-Fano kwa mabadiliko ya pointi za kuanzisha upya, upande wa kufuta unapata nafasi kwa njia ya mchemraba kupitia mandhari ya kukopa bila kugawanya
- Mwisho una namba ya jado, toleo, dalili ya hifadhi na uhakiki wa urefu, ikirudi kosa badala ya kuanguka kwa ingizo lililoukosekana, lililopotea au lililopangwa kwa ushujaa
- `get` inafanya utafutaji bila kugawanya mahali pa huku na inarudisha kipande cha thamani ya kukopwa, ikitoa mstari wa kuelekea pande mbili unaokumbatia kutafuta kwa mpangilio na kwa urahisi
- Uteuzi wa Rust salama kabisa, isiyo na `unsafe`

## Mfano wa Matumizi

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Kuandika vifuatito vya vitu vya watumiaji wengi vilivyopangwa kwa kuongezeka kwa makini kulingana na mpangilio wa mitambo.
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

  // Kuhakiki bila kugawanya na kutelema utafutaji wa pointi.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Kurefuka kufuatilizo cha kwanza kinacho zaidi au sawa na lengo na kuzungusha nyuma.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Maelezo ya Muungano

- `DEFAULT_RESTART_INTERVAL`：kigezo cha nafasi ya kuanzisha upya ya msingi
- `BlockBuilder`：msaji wa blokulu, ukitolea `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`：mandhari ya kusoma tu ya kukopa bila kugawanya inayotokana na vitambo vilivyosandishiwa, ikitoa `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`：mstari wa kuelekea pande mbili, ukitolea `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`：inakokotoa urefu wa kielelezo cha pamo cha juu zaidi cha vipande viwili vya vitambo kwa kutumia amri za vekta
- `Error`：kaulokosa ya kosa inayorudishwa wakati ujenzi au uhakiki hushindwa, ikikamilisha `Display` na `core::error::Error`
