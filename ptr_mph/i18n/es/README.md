# ptr_mph

Biblioteca de hash perfecto mínimo PtrHash para conjuntos estáticos de claves únicas. Compatible con `no_std` y con vistas de préstamo sin copia. Usa [eliasfano](https://crates.io/crates/eliasfano) para comprimir el remapeo de desbordamiento, ofrece hash de claves de bytes mediante [ihash](https://crates.io/crates/ihash) y acelera la mezcla por lotes de hashes y el cálculo de valores guía con [fearless_simd](https://crates.io/crates/fearless_simd).

Adecuada para escenarios como índices de diccionarios, tablas de enrutamiento estáticas e instantáneas de clave-valor de solo lectura que priorizan un bajo consumo de memoria y localización en tiempo constante.

${ ./bench.md }

## Características

- Emplea valores guía de ancho fijo y una estrategia de partición sesgada 60/30; prioriza la colocación en los contenedores grandes y la combina con la expulsión acotada tipo cuckoo
- Las ranuras de desbordamiento se codifican mediante [eliasfano](https://crates.io/crates/eliasfano) como una secuencia monótona no decreciente y admiten consultas por préstamo sin copia
- En tiempo de construcción, detecta colisiones de hash y rechaza la entrada para evitar conflictos silenciosos
- El formato de serialización incluye un número mágico y una comprobación de versión; en la fase de decodificación se validan rigurosamente los campos del encabezado, los límites de longitud y el dominio de valores del remapeo
- Proporciona `PtrMphRef` para tomar prestados directamente los bytes serializados, sin necesidad de asignaciones de memoria adicionales ni requisitos de alineación
- Implementación puramente segura en Rust, sin `unsafe`

## Ejemplo de uso

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Construye una tabla de hash perfecto mínimo a partir de un conjunto estático de claves de cadena.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifica que cada clave se mapee de forma única a una ranura dentro de 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Utiliza SIMD para mezclar por lotes los índices de consulta.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Construye una vista sin copia directamente a partir de los bytes serializados.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Descripción de la interfaz

- `PtrMph`: tabla de hash perfecto mínimo que posee el almacenamiento subyacente; ofrece `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` y `as_ref`
- `PtrMphRef`: vista de solo lectura sin copia basada en bytes serializados o en un `PtrMph`; ofrece `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` e `is_empty`
- `Error`: enumeración de errores devuelta en caso de fallos durante la construcción o la decodificación; implementa `Display` y `core::error::Error`
