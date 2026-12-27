# prefix_block

Biblioteca de codificación/decodificación de bloques ordenados e incrementales con prefijos y puntos de reinicio deterministas, compatible con `no_std` y vistas de préstamo sin copia.

Utiliza [eliasfano](https://crates.io/crates/eliasfano) para indexar de forma compacta los desplazamientos en bytes de los puntos de reinicio y [fearless_simd](https://crates.io/crates/fearless_simd) para calcular por vectorización la longitud del prefijo compartido entre claves adyacentes; adecuada para bloques de datos SST y bloques compactos de metadatos de objetos.

${ ./bench.md }

## Características

- Exige estrictamente que las claves escritas aumenten en orden de bytes; rechaza claves duplicadas o desordenadas
- Almacena, según el intervalo de reinicio, la clave completa y el sufijo incremental del prefijo, combinando la codificación de enteros de longitud variable para reducir la sobrecarga de prefijos repetidos
- Codifica los desplazamientos en bytes de los puntos de reinicio mediante Elias-Fano; el decodificador localiza mediante búsqueda binaria a través de vistas sin copia
- El final incluye un número mágico, versión, flags reservados y verificación de longitud; ante entradas truncadas, dañadas o con un formato inválido, devuelve un error en lugar de provocar un fallo
- `get` realiza la búsqueda sin asignar en el heap y devuelve un slice de préstamo; ofrece un cursor bidireccional para recorrer en orden secuencial e inverso
- Implementación en Rust puramente segura, sin ningún `unsafe`

## Ejemplo de uso

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Escribe claves de objetos multiquileno que aumenten estrictamente en orden de bytes.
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

  // Verifica sin copia y ejecuta una consulta puntual.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Localiza la primera clave mayor o igual que el objetivo y recorre hacia adelante.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Documentación de la interfaz

- `DEFAULT_RESTART_INTERVAL`: constante del intervalo predeterminado entre puntos de reinicio
- `BlockBuilder`: constructor de bloques que ofrece `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` y `finish_into`
- `BlockRef`: vista de solo lectura sin copia basada en bytes serializados, que ofrece `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` e `iter`
- `Cursor`: cursor bidireccional que ofrece `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` y `seek_to_last`
- `common_prefix_len`: calcula mediante instrucciones vectoriales la longitud del prefijo compartido más largo entre dos slices de bytes
- `Error`: enumeración de errores devuelta ante fallos de construcción o verificación; implementa `Display` y `core::error::Error`
