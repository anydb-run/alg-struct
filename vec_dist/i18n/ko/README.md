# vec_dist

벡터 검색 및 데이터베이스 거리 계산용 크로스 플랫폼 벡터화 연산자 라이브러리로, 안전 Rust 구현이며 `no_std`를 지원합니다. [fearless_simd](https://crates.io/crates/fearless_simd)를 사용하여 부동소수점 및 제로카피 리틀엔디언 바이트 슬라이스 거리 코어 함수를 가속화하고, 무행렬 고속 월시-아다마 변환과 1비트 이진 양자화 추정기를 제공합니다.

## 특징

- 거리 코어 함수: 맨하튼 거리、제곱 유클리드 거리、유클리드 거리、내적、코사인 거리 및 2-노름을 지원하며, 리틀엔디언 바이트 슬라이스를 직접 읽는 제로카피 버전을 제공합니다
- 무행렬 직교 회전: `fwht_in_place`가 벡터화된 나비 연산을 통해 정규화된 고속 월시-아다마 변환을 인플레이스로 수행합니다
- 1비트 이진 양자화: `BinaryQuantizer`와 `BinaryCode`가 결정론적 부호 반전과 직교 회전을 결합하여 고차원 벡터를 압축하고, 내적 및 제곱 유클리드 거리의 편향 없는 추정을 제공합니다
- `unsafe` 제로 구현, `no_std` + `alloc` 지원

## 사용 예시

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

  // 무행렬 직교 회전에 기반한 1비트 이진 양자화 추정.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## 인터페이스 설명

- `l1_f32`、`l2_sq_f32`、`l2_f32`、`dot_f32`、`cosine_f32`、`l2_norm_f32`: 슬라이스 벡터 거리 함수
- `l1_f32_le`、`l2_sq_f32_le`、`dot_f32_le`、`cosine_f32_le`、`l2_norm_f32_le`: 리틀엔디언 원시 바이트 슬라이스 제로카피 거리 함수
- `fwht_in_place`: 인플레이스 정규화 고속 월시-아다마 변환
- `BinaryQuantizer`와 `BinaryCode`: 1비트 양자화 인코딩 및 추정 인터페이스
- `Error`: 차원 불일치、바이트 길이 무효、빈 벡터 오류 열거형
