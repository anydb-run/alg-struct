# eliasfano

Biblioteca compacta de codificación e decodificación Elias-Fano para secuencias monótonas non decrecentes de `u64`, compatible con `no_std` e con vistas de préstamo sen copia, que acelera mediante [fearless_simd](https://crates.io/crates/fearless_simd) a separación e restauración por lotes dos bits de orde baixa e alta.

Adecuada para escenarios cunha secuencia ordenada de enteiros sensible ao espazo, como índices de desprazamento de bloques SST ou listas invertidas.

${ ./bench.md }

## Características

- Almacenamento combinado dun array compacto de bits de orde baixa e dun mapa de bits de orde alta codificado unariamente, cun espazo próximo ao límite teórico da información
- Índice `select1` con mostraxe periódica, compatible con lectura aleatoria en tempo constante e consultas rápidas do sucesor
- Formato de serialización con número máxico e comprobación de versión; durante a decodificación compróbanse estritamente a lonxitude, os bits de recheo, os índices de mostraxe, os límites de desbordamento e a monotonicidade
- Proporciona `EliasFanoRef` para tomar prestados directamente os bytes serializados, sen asignación adicional de memoria nin requisitos de aliñación
- Implementación totalmente segura en Rust, sen ningún `unsafe`

## Exemplo de uso

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Constrúe unha secuencia monótona non decrecente de desprazamentos, como as posicións dos bloques SST ou unha lista invertida.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Lectura aleatoria e consulta do sucesor.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Lectura aleatoria por lotes.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Constrúe directamente unha vista sen copia a partir dos bytes serializados.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Descrición das interfaces

- `EliasFano`：estrutura de codificación e decodificación que posúe o almacenamento subxacente e ofrece `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` e `bits_per_entry`
- `EliasFanoRef`：vista de só lectura sen copia baseada en bytes serializados ou en `EliasFano`, que ofrece `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` e `max_val`
- `Iter`：iterador que percorre todos os valores en orde e implementa `Iterator` e `ExactSizeIterator`
- `Error`：enumeración de erros que se devolve cando a codificación ou a comprobación fallan, e que implementa `Display` e `core::error::Error`
