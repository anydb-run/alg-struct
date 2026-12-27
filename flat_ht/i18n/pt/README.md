# flat_ht

Biblioteca de tabelas de hash planas com detecção vetorial para operadores de junção por hash, agregação por hash e remoção de duplicatas em bancos de dados, implementada em Rust puramente segura e compatível com `no_std`. Com o auxílio do [fearless_simd](https://crates.io/crates/fearless_simd), realiza a correspondência paralela de 16 bytes de controle por vez, combinando fingerprints de 7 bits com uma carga máxima de 87,5% para aumentar a densidade de acertos de cache.

## Recursos

- Grupos vetoriais de controle de 16 slots: `match_byte` filtra paralelamente os bytes de controle, permitindo descartar a maioria das detecções inválidas com uma única leitura de linha de cache
- `FlatMultiMap`: lista encadeada de linhas incorporada que monitora a carga por diferentes slots de hash; a sobrecarga de chaves duplicadas não aciona expansões desnecessárias, e ao ultrapassar o limite de índice de 32 bits retorna um erro explícito
- `FlatGroupTable`: aloca números de grupo contínuos e densos para agregação por hash e remoção de duplicatas, mantendo os dados das chaves em buffers colunares externos ou de pool de memória, sem necessidade de cópia
- Implementação com zero `unsafe`, compatível com `no_std` e `alloc`

## Exemplo de uso

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mapeamento multivalorado no lado da construção da junção por hash, compatível com chaves duplicadas e linhas com valores nulos.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabela de números de grupo contínuos para agregação por hash e remoção de duplicatas.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Descrição das interfaces

- `FlatMultiMap` e `ChainIter`: tabela de hash com lista encadeada de linhas multivaloradas e iterador encadeado, oferecendo `push_many`, `lookup`, `probe`, `probe_batch`, `clear` e `release`
- `FlatGroupTable`: tabela de hash com números de grupo densos, oferecendo `find`, `find_or_insert` e `clear`
- `match_byte`: função de correspondência vetorial para grupos de controle de 16 bytes
- `Error`: enumeração de erro para índice que ultrapassa o limite
