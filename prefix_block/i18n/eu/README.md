# prefix_block

Hasiera-berrabiarazte-puntuen prefikso-incremental ordenatuko blokeen kodetze-deskodetze liburutegia deterministikoa, `no_std` eta zero-kopiatutako prestamenduen eremua onartzen duena.

[eliasfano](https://crates.io/crates/eliasfano) erabiltzen du hasiera-berrabiarazte-puntuen byte-desplazamendua trinko indexatzeko, eta [fearless_simd](https://crates.io/crates/fearless_simd) ondoan dauden giltzen prefikso partekatuaren luzera bektoreiztuz kalkulatzeko; SST datu-blokeetarako eta objektuen metadatu-bloke trinkoetarako egokia da.

${ ./bench.md }

## Ezaugarriak

- Idatzi beharreko giltzak byte-ordenaren arabera zorrotz gero eta handiagoak izatea derrigorrezkoa da; giltza bikoitzak edo ordena okerrekoak baztertzen ditu.
- Hasiera-berrabiarazte-tarteen arabera gordetzen ditu giltza osoak eta prefikso-incrementalen sufijoa; zenbaki osoen kodetze aldakorrarekin batera, prefikso errepikatuaren gainkostua murrizten du.
- Elias-Fano kodetzea erabiltzen du hasiera-berrabiarazte-puntuen byte-desplazamenduetarako; deskodetze-aldeak bilaketa binarioa egiten du zero-kopiatutako prestamenduen bidez.
- Amaieran du zenbaki magiko baten, bertsio baten, bandera erreserbatuak eta luzeraren egiaztapen bat; sarrera moztu, hondatu edo kokapen bidegabeek errorea itzultzen dute, huts egitea eragin gabe.
- `get` funtzioak bilaketa egiten du pilaren banaketa gabe eta prestamendu-balio-slice bat itzultzen du; bi noranzkoko markagailua eskaintzen du, sekuentzialki zein alderantziz ibiltzeko.
- Rust seguru garbiaren inplementazioa, `unsafe` erabili gabe.

## Erabilera-adibidea

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Idatzi byte-ordenaren arabera zorrotz gero eta handiagoak diren hainbat arduradunen objektu-giltzak.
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

  // Egiaztatu zero-kopiatutako datuak eta egin puntu-bilaketa.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Aurkitu helburua baino handiagoa edo berdina den lehen giltza eta aurrerantz ibili.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Interfazearen azalpena

- `DEFAULT_RESTART_INTERVAL`: hasiera-berrabiarazte-puntuen arteko tartea finkatzen duen balio konstantea.
- `BlockBuilder`: blokearen eraikitzailea; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` eta `finish_into` metodoak eskaintzen ditu.
- `BlockRef`: byte serializatuetan oinarritutako irakurketa-soilik eta zero-kopiatutako prestamena; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` eta `iter` metodoak eskaintzen ditu.
- `Cursor`: bi noranzkoko markagailua; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` eta `seek_to_last` metodoak eskaintzen ditu.
- `common_prefix_len`: bektore-instrukzioen bidez bi byte-sliceren prefikso partekatuaren gehieneko luzera kalkulatzen du.
- `Error`: eraikuntza- eta egiaztapen-hutsegiteetan itzultzen den erroreen enumerazioa; `Display` eta `core::error::Error` inplementatzen ditu.
