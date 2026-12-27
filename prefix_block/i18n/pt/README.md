# prefix_block

Biblioteca de codificação/decodificação de blocos ordenados e incrementais com prefixos de pontos de reinício determinísticos, compatível com `no_std` e com visualizações de empréstimo sem cópia.

Utiliza [eliasfano](https://crates.io/crates/eliasfano) para indexar de forma compacta os deslocamentos em bytes dos pontos de reinício e [fearless_simd](https://crates.io/crates/fearless_simd) para calcular vetorialmente o comprimento do prefixo compartilhado entre chaves adjacentes, sendo adequada para blocos de dados SST e blocos compactos de metadados de objetos.

${ ./bench.md }

## Recursos

- Exige estritamente que as chaves escritas aumentem em ordem de bytes, rejeitando chaves duplicadas ou fora de ordem
- Armazena a chave completa e o sufixo incremental do prefixo de acordo com o intervalo de reinício, combinando codificação de inteiros de comprimento variável para reduzir a sobrecarga de prefixos repetidos
- Codifica os deslocamentos em bytes dos pontos de reinício com Elias-Fano, permitindo que o lado da decodificação localize os pontos por meio de busca binária em visualizações sem cópia
- Inclui no final um número mágico, versão, flags de reserva e verificação de comprimento; para entradas truncadas, corrompidas ou com layout inválido, retorna um erro em vez de causar falha
- O `get` realiza a busca sem alocação no heap e retorna um fatiamento de valor emprestado, oferecendo um cursor bidirecional para percorrer em ordem sequencial ou inversa
- Implementação puramente segura em Rust, sem nenhum `unsafe`

## Exemplo de uso

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Escreve chaves de objetos multilocatários que aumentam estritamente em ordem de bytes.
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

  // Verifica sem cópia e executa uma busca por ponto.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Localiza a primeira chave maior ou igual ao alvo e percorre para frente.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Documentação da interface

- `DEFAULT_RESTART_INTERVAL`: constante padrão para o intervalo entre pontos de reinício
- `BlockBuilder`: construtor de blocos, que oferece `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` e `finish_into`
- `BlockRef`: visualização somente leitura sem cópia baseada em bytes serializados, que oferece `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` e `iter`
- `Cursor`: cursor bidirecional, que oferece `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` e `seek_to_last`
- `common_prefix_len`: calcula, por meio de instruções vetoriais, o comprimento do prefixo compartilhado mais longo entre dois fatiamentos de bytes
- `Error`: enumeração de erros retornada em caso de falha na construção ou verificação, implementando `Display` e `core::error::Error`
