# prefix_block

Llyfrgell codio a dadgodio blociau trefnus gyda chynnyddiant rhagflas pwyntiau ailgychwyn, pendant, sy'n cefnogi `no_std` a golygfa bendithol heb gopïo.

Mae'n defnyddio [eliasfano](https://crates.io/crates/eliasfano) i indecsio'n gryn ysgytwadau bait pwyntiau ailgychwyn, a defnyddio [fearless_simd](https://crates.io/crates/fearless_simd) i gyfrifo'n fectorol hyd y rhagflas a rennir gan allweddau cyfagos; addas ar gyfer blociau data SST a blociau metaddata gwrthrychau cryno.

${ ./bench.md }

## Nodweddion

- Mae'n mynnu'n llym y dylid ysgrifennu allweddau mewn trefn faindodol gynyddol, ac mae'n gwrthod allweddau dyblyg neu anhrefnus
- Yn storio allwedd lawn a'r rhagddodiadau cynyddol rhagflas ar y cyfnod ailgychwyn, gan ddefnyddio codio cyfanrifau hyd amrywiol i leihau'r gost ychwanegol o ragfflasau dyblyg
- Mae'n defnyddio codiad Elias-Fano ar ysgytwadau bait pwyntiau ailgychwyn, a gall y rhan ddatgodi ddefnyddio golygfa heb gopïo i ddod o hyd i'r safle drwy chwilio deuaidd
- Mae'r pen olaf yn cynnwys rhif hud, fersiwn, flag cadw a gwiriad hyd; os yw'r mewnbwn wedi'i dorri, wedi'i ddifrodi neu'n ddefnyddio cynllun anghyfreithlon, mae'n dychwelyd gwall yn hytrach na chymell chwalu
- Nid yw `get` yn neilltuo unrhyw beth ar y pile, ond yn chwilio ac yn dychwelyd darn o werthoedd benthyg; mae'n darparu cwrl dwyochrog ar gyfer treialu mewn trefn flaenorol ac ôl-ddilyniadol
- Gweithrediad Rust sy'n hollol ddiogel, heb unrhyw `unsafe`

## Dangosiad o ddefnydd

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Ysgrifennu allweddau gwrthrychau aml-tenant sy'n cynyddu'n llym yn ôl trefn faindodol.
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

  // Gwiriad heb gopïo a chynnal chwiliad pwynt.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Dod o hyd i'r allwedd gyntaf sy'n fwy na neu'n hafal i'r targed a threialu ymlaen.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Esboniad o'r rhyngwyneb

- `DEFAULT_RESTART_INTERVAL`: cysonyn arferol ar gyfer y cyfnod rhwng pwyntiau ailgychwyn
- `BlockBuilder`: adeiladwr bloc sy'n darparu `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` a `finish_into`
- `BlockRef`: golygfa darllen-unig heb gopïo sy'n seiliedig ar fydau wedi'u serialeiddio, sy'n darparu `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` a `iter`
- `Cursor`: cwrl dwyochrog sy'n darparu `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` a `seek_to_last`
- `common_prefix_len`: cyfrifo hyd y rhagflas hiraf a rennir gan ddau ddarn bait, gan ddefnyddio gorchmynion fector
- `Error`: enigma o wallau a ddychwelir pan fydd adeiladu neu wirio yn methu, sy'n gweithredu `Display` a `core::error::Error`
