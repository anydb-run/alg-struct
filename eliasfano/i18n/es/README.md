# eliasfano

Biblioteca compacta de codificación y decodificación Elias-Fano para secuencias monótonas no decrecientes de `u64`, compatible con `no_std` y con vistas de préstamo sin copia, que además acelera mediante [fearless_simd](https://crates.io/crates/fearless_simd) la división y reconstrucción por lotes de bits de orden superior e inferior.

Adecuada para escenarios con secuencias ordenadas de enteros sensibles al espacio, como índices de desplazamiento de bloques SST o listas invertidas.

${ ./bench.md }

## Características

- Almacenamiento combinado de un array compacto de bits de orden inferior y un mapa de bits de orden superior codificado unariamente, con un uso de espacio próximo al límite teórico de la teoría de la información
- Índice `select1` con muestreo periódico, que permite lecturas aleatorias en tiempo constante y búsquedas rápidas del sucesor
- Formato de serialización con número mágico y comprobación de versión; durante la decodificación se verifican estrictamente la longitud, los bits de relleno, los índices de muestreo, los límites de desbordamiento y la monotonicidad
- Proporciona `EliasFanoRef` para tomar prestados directamente los bytes serializados, sin necesidad de asignación adicional de memoria ni requisitos de alineación
- Implementación puramente segura en Rust, sin `unsafe`

## Ejemplo de uso

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Construir una secuencia monótona no decreciente de desplazamientos, como las posiciones de los bloques SST o una lista invertida.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Realizar lecturas aleatorias y búsquedas del sucesor.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Realizar lecturas aleatorias por lotes.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Crear una vista sin copia directamente a partir de los bytes serializados.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Descripción de la interfaz

- `EliasFano`: estructura de codificación y decodificación que posee el almacenamiento subyacente y ofrece `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` y `bits_per_entry`
- `EliasFanoRef`: vista de solo lectura sin copia basada en bytes serializados o en un `EliasFano`, que ofrece `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` y `max_val`
- `Iter`: iterador que recorre todos los valores en orden y que implementa `Iterator` y `ExactSizeIterator`
- `Error`: enumeración de errores que se devuelve cuando la codificación o la comprobación fallan, y que implementa `Display` y `core::error::Error`
