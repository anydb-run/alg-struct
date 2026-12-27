# ptr_mph

Biblioteca de hash perfecto mínimo PtrHash orientada a conxuntos estáticos de claves únicas, compatible con `no_std` e con vistas de préstamo sen copia; emprega [eliasfano](https://crates.io/crates/eliasfano) para comprimir o reasignamento por desbordamento, ofrece hash de claves de bytes mediante [ihash](https://crates.io/crates/ihash) e acelera a mestura por lotes de hashes e o cálculo dos valores guía con [fearless_simd](https://crates.io/crates/fearless_simd).

Adecuada para escenarios como índices de dicionarios, táboas de enrutamento estáticas e instantáneas de claves-valor de só lectura que requiren un baixo consumo de memoria e localización en tempo constante.

${ ./bench.md }

## Características

- Emprega valores guía de anchura fixa e unha estratexia de agrupación sesgada 60/30, priorizando a colocación nos grupos grandes e combinándoa coa expulsión acoutada de tipo cuckoo.
- As posicións de desbordamento codifícanse mediante [eliasfano](https://crates.io/crates/eliasfano) como unha secuencia monótona non decrecente, permitindo consultas por préstamo sen copia.
- Durante a construción, detecta hashes duplicados e rexeita a entrada para evitar conflitos silenciosos.
- O formato de serialización inclúe un número máxico e unha comprobación de versión; durante a descodificación, valídanse estritamente os campos do encabezado, os límites de lonxitude e o rango dos valores de reasignamento.
- Ofrece `PtrMphRef` para tomar directamente emprestados os bytes serializados, sen asignacións de memoria adicionais nin requisitos de aliñamento.
- Implementación puramente segura en Rust, sen ningún `unsafe`.

## Exemplo de uso

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Constrúe unha táboa de hash perfecto mínimo a partir dun conxunto estático de claves de cadeas.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifica que cada clave se mapee de maneira única a unha posición dentro de 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Emprega SIMD para mesturar por lotes os índices das consultas.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Constrúe directamente vistas sen copia a partir dos bytes serializados.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Descrición das interfaces

- `PtrMph`: táboa de hash perfecto mínimo que posúe o almacenamento subxacente e ofrece `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` e `as_ref`.
- `PtrMphRef`: vista de só lectura sen copia baseada en bytes serializados ou nun `PtrMph`, que ofrece `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` e `is_empty`.
- `Error`: enumeración de erros devolta en caso de fallos durante a construción ou a descodificación, que implementa `Display` e `core::error::Error`.
