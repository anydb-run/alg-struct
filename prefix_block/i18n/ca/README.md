# prefix_block

Biblioteca de codificació i descodificació de blocs ordenats amb increment de prefixos en punts de reinici deterministes, compatible amb `no_std` i vistes d'emprèstit sense còpia.

Utilitza [eliasfano](https://crates.io/crates/eliasfano) per indexar de manera compacta els desplaçaments en bytes dels punts de reinici i [fearless_simd](https://crates.io/crates/fearless_simd) per calcular vectoritzadament la longitud del prefix compartit entre claus adjacents; és adequada per a blocs de dades SST i blocs compactes de metadades d'objectes.

${ ./bench.md }

## Funcionalitats

- Exigeix estrictament que les claus escrites siguin creixents per ordre de bytes; rebutja claus duplicades o fora d'ordre
- Emmagatzema, segons l'interval de reinici, les claus completes i els sufixos incrementals dels prefixos; combina això amb la codificació d'enters de longitud variable per reduir la sobrecàrrega dels prefixos repetits
- Codifica els desplaçaments en bytes dels punts de reinici mitjançant Elias-Fano; el descodificador els localitza mitjançant cerca binària a partir de vistes sense còpia
- La cua inclou una màgia, una versió, indicadors reservats i una comprovació de longitud; davant d'entrades truncades, danyades o amb una disposició invàlida, retorna un error en lloc de provocar un bloqueig
- `get` cerca sense asignar memòria al heap i retorna un fragment de valors emprèstit; ofereix un cursor bidireccional per recórrer en sentit directe i invers
- Implementació en Rust totalment segura, sense cap `unsafe`

## Exemple d'ús

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Escriu claus d'objectes multinquilins que creixen estrictament per ordre de bytes.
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

  // Comprova sense còpia i executa una cerca puntual.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Localitza la primera clau major o igual que l'objectiu i recorre cap endavant.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Documentació de la interfície

- `DEFAULT_RESTART_INTERVAL`: constant predeterminada per a l'interval entre punts de reinici
- `BlockBuilder`: constructor de blocs que ofereix `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` i `finish_into`
- `BlockRef`: vista de només lectura sense còpia basada en bytes serialitzats, que ofereix `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` i `iter`
- `Cursor`: cursor bidireccional que ofereix `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` i `seek_to_last`
- `common_prefix_len`: calcula, mitjançant instruccions vectorials, la longitud del prefix compartit més llarg entre dos fragments de bytes
- `Error`: enumeració d'errors retornada quan el procés de construcció i validació fallida, implementa `Display` i `core::error::Error`
