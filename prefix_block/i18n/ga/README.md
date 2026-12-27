# prefix_block

Leabharlann codec bloc ordaithe le pointe aththosaithe sainiúil agus méadrú réamhán; tacaíonn le `no_std` agus le hamhairc iasachta nialas-cóipe.

Úsáidtear [eliasfano](https://crates.io/crates/eliasfano) chun sleamhnáin bheite pointí aththosaithe a innéacsáil go dlúith, agus [fearless_simd](https://crates.io/crates/fearless_simd) chun fad an réamhán roinnte idir eochracha in aice lena chéile a ríomh trí veicteoireacht; oiriúnach do bhloic dháta SST agus do bhloic mheiteashoimh eonnocht dlúith.

${ ./bench.md }

## Tréithe

- Cáiltear go docht go mbeidh eochracha a scríobh ag méadú de réir ord beite; diúltaítear do dhúbailt nó do cheann as oird
- Stóráltar eochracha iomlána agus iarsheanchaíonna mhéadraitheacha réamhán ag eatramh aththosaithe, i gcomhaire le codeáil slán uill fhliathrach chun costas dhúbailt réamhán a laghdú
- Codeáiltear sleamhnáin bheite pointí aththosaithe le Elias-Fano; ní dhéanann an t-ábhar díchodála ach suiteáil dhá chuidiúla trí amhairc nialas-cóipe
- Tá uimhir mhág, leagan, comhartha cúltaca agus seiceáil fhaid ar an eire; faighistear earráid do chur isteach gearrtha, corromtha nó leagan neamhghlactha gan titim a bhrú
- Déanann `get` cuair gan dhíleáil stoic agus filleann sí sliseanna luacha iasachta; soláthraítear cúrsa dé-threosach chun trasdul ar aghaidh agus ar shiúil a thacaíon
- Gléas Rust sláintiúil glan, nialas `unsafe`

## Sampla Úsáide

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Scríobh eochracha eonnocht ilmhuintigh a bhíonn ag méadú go docht de réir ord beite.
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

  // Seiceáil nialas-cóipe agus rith cuair phointe.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Suíomh an chéad eochair atá níos mó ná nó cothrom le sprioc agus trasdul ar aghaidh.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Míniú Eangán

- `DEFAULT_RESTART_INTERVAL`: Tairiseach eatramh aththosaithe réamhshocraithe
- `BlockBuilder`: Tógálach bloc, soláthraíonn `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: Amharc léamh amháin nialas-cóipe bunaithe ar bheith sheicheamhaithe, soláthraíonn `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: Cúrsa dé-threosach, soláthraíonn `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: Ríomhann fad an réamhán roinnte is faide idir dhá shean beite trí theorchaí veicteoireachta
- `Error`: Eangán earráide a filltear nuair a theip ar thógáil nó ar sheiceáil; shocraíonn sé `Display` agus `core::error::Error`
