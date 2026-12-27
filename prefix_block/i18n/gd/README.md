# prefix_block

Leabharlann còdachaidh is dì-chòdachaidh airson bloighean òrduichte le meudachadh ro-ràdh aig puingean ath-tòiseachaidh chinnte, a' toirt taic do `no_std` agus seallaidhean iasaid gun leth-bhreac.

Tha e a' cleachdadh [eliasfano](https://crates.io/crates/eliasfano) gus suidheachaidhean baitheadh nam puingean ath-tòiseachaidh a chlàradh gu dlùth, agus [fearless_simd](https://crates.io/crates/fearless_simd) gus fad a' ro-ràdh cho-roinnte eadar iuchraichean ri taobh a chèile a choimpiutachadh le vectorachadh; tha e freagarrach airson bloighean dàta SST agus bloighean meata-dàta oibseactan dlùth.

${ ./bench.md }

## Feartan

- Feumar iuchraichean a sgrìobhas tu a chumail ann an òrdugh baitheadh àrdachaidh; chan eilear a' gabhail ri iuchraichean dùblaichte no mì-òrduichte.
- Stòras iuchair iomlan agus sufix meudachaidh a' ro-ràdh a rèir eadar-ama ath-tòiseachaidh, agus cleachd còdachadh slànu-àireamhan le fad caochlaideach gus cosgais ro-ràdh dùblaichte a lùghdachadh.
- Cleachd còdachadh Elias-Fano airson suidheachaidhean baitheadh nam puingean ath-tòiseachaidh; lorgaidh an taobh dì-chòdachaidh suidheachadh le lorg dà-choitcheann tro shealladh gun leth-bhreac.
- Tha magic number, dreach, comharran glèidhte agus dearbhadh fada aig an deireadh; airson ionadachadh a tha ro ghoirid, millte no aig a bheil structar mì-laghail, thillear mearachd seach cras.
- Tha `get` a' dèanamh lorg gun leasachd air an heap agus a' tilleadh sliseag luach iasaid, a' toirt cùrsair dà-shligheach airson trèanaidh àrd-ùrlair is ìsle-ùrlair.
- Co-dhùnadh Rust làn-àrd-ìre, gun `unsafe` idir.

## Demo cleachdaidh

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Sgrìobh iuchraichean oibseact ioma-theannachaidh a tha ag àrdachadh gu teann a rèir òrdugh baitheadh.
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

  // Dèan dearbhadh gun leth-bhreac agus cuir rannsachadh puing gu buil.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lorg a' chiad iuchair as motha no co-ionann ris an targaid agus trèanaidh air adhart.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Mìneachadh nan eadar-aghaidhean

- `DEFAULT_RESTART_INTERVAL`: cunbhalach airson eadar-ama ath-tòiseachaidh àbhaisteach.
- `BlockBuilder`: togair-bhloighean a tha a' toirt seachad `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` agus `finish_into`.
- `BlockRef`: sealladh leughaidh a-mhàin gun leth-bhreac stèidhichte air baitheadh sèirialaichte, a tha a' toirt seachad `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` agus `iter`.
- `Cursor`: cùrsair dà-shligheach a tha a' toirt seachad `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` agus `seek_to_last`.
- `common_prefix_len`: a' cle
- `Error`：an enum mearachd a thillear nuair a dh'fhàilligich togail agus dearbhadh, a' cur an gnìomh `Display` agus `core::error::Error`
