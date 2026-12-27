# prefix_block

Biblioteca de codificación/decodificación de bloques ordenados e incrementais con prefixos e puntos de reinicio deterministas, compatible con `no_std` e con vistas de préstamo sen copia.

Emprega [eliasfano](https://crates.io/crates/eliasfano) para indexar de forma compacta os desplazamentos en bytes dos puntos de reinicio, e [fearless_simd](https://crates.io/crates/fearless_simd) para calcular por vectorización a lonxitude do prefixo compartido entre claves adxacentes; axeitada para bloques de datos SST e bloques compactos de metadatos de obxectos.

${ ./bench.md }

## Características

- Esíxese estritamente que as claves escritas aumenten por orde de bytes; rexeitanse as claves duplicadas ou fóra de orde
- Almacena, segundo o intervalo de reinicio, as claves completas e os sufixos incrementais dos prefixos, combinándoos con codificación de enteiros de lonxitude variable para reducir a sobrecarga dos prefixos repetidos
- Codifica os desplazamentos en bytes dos puntos de reinicio mediante Elias-Fano; o descodificador localízalos mediante busca binaria a partir dunha vista sen copia
- A cola inclúe un número máxico, unha versión, indicadores reservados e unha comprobación de lonxitude; ante entradas truncadas, danadas ou cunha disposición inválida, devolve un erro en lugar de provocar un fallo
- `get` realiza a busca sen asignación en heap e devolve un slice de valores prestados; ofrece un cursor bidireccional que permite percorrer en orde directa e inversa
- Implementación en Rust puramente segura, sen ningún `unsafe`

## Exemplo de uso

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Escribir claves de obxectos multinquilino que aumenten estritamente por orde de bytes.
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

  // Comprobar sen copia e executar unha busca por punto.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Localizar a primeira clave maior ou igual que o obxectivo e percorrer cara adiante.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Descrición da interface

- `DEFAULT_RESTART_INTERVAL`: constante predeterminada do intervalo entre puntos de reinicio
- `BlockBuilder`: construtor de bloques que ofrece `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` e `finish_into`
- `BlockRef`: vista de só lectura sen copia baseada en bytes serializados, que ofrece `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` e `iter`
- `Cursor`: cursor bidireccional que ofrece `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` e `seek_to_last`
- `common_prefix_len`: calcula mediante instrucións vectorizadas a lonxitude do prefixo compartido máis longo entre dous slices de bytes
- `Error`: enumeración de erros devolta ante fallos de construción ou comprobación; implementa `Display` e `core::error::Error`
