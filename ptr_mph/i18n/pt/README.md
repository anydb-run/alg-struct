# ptr_mph

Biblioteca de hash perfeito mínimo do PtrHash para conjuntos de chaves estáticas e únicas, com suporte a `no_std` e views de empréstimo com cópia zero, utilizando [eliasfano](https://crates.io/crates/eliasfano) para compressão do remapeamento de estouro, [ihash](https://crates.io/crates/ihash) para hash de chaves de byte e [fearless_simd](https://crates.io/crates/fearless_simd) para aceleração da mistura de hash em lote e do cálculo de valores de pivô.

Indicado para cenários que buscam baixo consumo de memória e localização em tempo constante, como índices de dicionário, tabelas de roteamento estáticas e snapshots de chave-valor somente leitura.

${ ./bench.md }

## Características

- Emprega valores de pivô de largura fixa e estratégia de buckets enviesados 60/30, com colocação prioritária em buckets maiores e expulsão de cuquaro com limite
- Slots de estouro codificados como sequência monotonicamente não decrescente via [eliasfano](https://crates.io/crates/eliasfano), com suporte a consultas por empréstimo com cópia zero
- Detecta hashes duplicados no momento da construção e rejeita a entrada, evitando conflitos silenciosos
- O formato de serialização inclui magic number e verificação de versão; a fase de decodificação valida estritamente os campos do cabeçalho, os limites de comprimento e o intervalo de valores de remapeamento
- Fornece `PtrMphRef` para empréstimo direto dos bytes serializados, sem alocação de memória adicional nem requisitos de alinhamento
- Implementação em Rust 100% seguro, zero `unsafe`

## Demonstração de uso

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Constrói uma tabela de hash perfeito mínimo a partir de um conjunto estático de chaves de string.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifica que cada chave mapeia unicamente para um slot em 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Utiliza SIMD para mistura em lote e consulta de índices.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Constrói uma view de cópia zero diretamente dos bytes serializados.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Descrição da interface

- `PtrMph`: tabela de hash perfeito mínimo com posse do armazenamento subjacente; fornece `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: view somente leitura com cópia zero com base em bytes serializados ou `PtrMph`; fornece `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: enumeração de erros retornada em caso de falha na construção ou decodificação; implementa `Display` e `core::error::Error`
