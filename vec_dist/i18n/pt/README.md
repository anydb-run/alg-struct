# vec_dist

Biblioteca de operadores vetoriais multiplataforma para recuperação vetorial e cálculo de distâncias em bancos de dados, implementada inteiramente em Rust seguro com suporte a `no_std`. Acelera funções de núcleo de distância para ponto flutuante e fatias de bytes little-endian com zero cópia por meio do [fearless_simd](https://crates.io/crates/fearless_simd), além de oferecer transformada rápida de Walsh-Adama sem matrizes e um estimador de quantização binária de 1 bit.

## Recursos

- Funções de núcleo de distância: abrangem distância de Manhattan, distância euclidiana ao quadrado, distância euclidiana, produto interno, distância coseno e norma L2, além de versões com zero cópia que leem diretamente fatias de bytes little-endian
- Rotação ortogonal sem matrizes: `fwht_in_place` executa a transformada rápida de Walsh-Adama normalizada in-place por meio de operações vetorizadas do tipo borboleta
- Quantização binária de 1 bit: `BinaryQuantizer` e `BinaryCode` combinam inversão determinística de sinal e rotação ortogonal para comprimir vetores de alta dimensão, fornecendo estimativas não viesadas do produto interno e da distância euclidiana ao quadrado
- Implementação com zero `unsafe`, compatível com `no_std` e `alloc`

## Exemplo de uso

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // Estimativa por quantização binária de 1 bit baseada em rotação ortogonal sem matrizes.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Descrição das interfaces

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: funções de distância para vetores em fatias
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: funções de distância com zero cópia para fatias brutas de bytes little-endian
- `fwht_in_place`: transformada rápida de Walsh-Adama normalizada in-place
- `BinaryQuantizer` e `BinaryCode`: interfaces de codificação e estimativa para quantização de 1 bit
- `Error`: enumeração de erros para dimensões incompatíveis, comprimento de bytes inválido e vetores vazios
