# prefix_block

Deterministiese herstartpunt-prefix-incrementale geordende blok-kodeer-/dekodeerbibliotheek, met ondersteuning vir `no_std` en nul-kopieer-geleende vertonings.

Gebruik [eliasfano](https://crates.io/crates/eliasfano) om die byte-afwykings van herstartpunte kompak te indekseer en [fearless_simd](https://crates.io/crates/fearless_simd) om die gedeelde prefixlengte van aangrensende sleutels vektoriseer te bereken; geskik vir SST-datablokke en kompakte objekmetadatablokke.

${ ./bench.md }

## Kenmerke

- Vereis streng dat geskrewe sleutels in bytevolgorde toenemend wees; herhalende of wanordelike sleutels word geweier
- Stoor volledige sleutels en prefix-incrementale suffikse volgens die herstartinterval, en verminder die oorkop van herhalende prefixes deur veranderlike-lengte-heeltal-kodering
- Gebruik Elias-Fano-kodering vir die byte-afwykings van herstartpunte; die dekodeerder lokaliseer binêr deur 'n nul-kopieer-uitkyk
- Die stert bevat 'n magiese getal, weergawe, voorbehouvlagte en lengteverifikasie; afgekapte, beskadigde of ongeldige uitleginvoer lewer 'n fout terug sonder om 'n ineenstorting te veroorsaak
- `get` soek sonder hooptoewysing en lewer 'n gesnyde geleende waarde terug; bied 'n tweerigtingkursor vir volgorde- en omgekeerde deurloop
- 'n Volledig veilige Rust-implementering, nul `unsafe`

## Gebruiksdemonstrasie

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Skryf multi-tenant-objeksleutels wat streng in bytevolgorde toenemend is.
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

  // Voer nul-kopieer-verifikasie en 'n puntsoektog uit.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lokaliseer die eerste sleutel wat groter as of gelyk aan die teiken is en loop vorentoe.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Koppelvlakopsomming

- `DEFAULT_RESTART_INTERVAL`: die verstekherstartinterval-konstante
- `BlockBuilder`: 'n blokbouwer wat `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` en `finish_into` bied
- `BlockRef`: 'n nul-kopieer-lees-uitkyk gebaseer op geserialiseerde bytes wat `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` en `iter` bied
- `Cursor`: 'n tweerigtingkursor wat `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` en `seek_to_last` bied
- `common_prefix_len`: bereken die lengte van die langste gedeelde prefix tussen twee bytesnitte met behulp van vektorinstruksies
- `Error`: 'n fout-opsomming wat teruggegee word wanneer konstruksie of verifikasie misluk; implementeer `Display` en `core::error::Error`
