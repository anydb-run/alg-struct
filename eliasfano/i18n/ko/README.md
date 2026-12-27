# eliasfano

단조 비감소 `u64` 시퀀스를 위한 컴팩트 Elias-Fano 인코딩/디코딩 라이브러리로, `no_std` 및 제로-복사 대여 뷰를 지원하며 [fearless_simd](https://crates.io/crates/fearless_simd)를 통해 배치 상/하위 비트 분리와 복원을 가속합니다.

SST 블록 오프셋 인덱스, 역색인 리스트 등 공간 민감한 정렬 정수 시퀀스 시나리오에 적합합니다.

${ ./bench.md }

## 기능

- 비트 컴팩트 하위 비트 배열과 1진 인코딩 상위 비트 비트맵을 조합 저장하며, 공간 사용량이 정보 이론적 하한에 근접
- `select1` 인덱스를 주기적으로 샘플링하여 상수 시간 랜덤 액세스와 빠른 후속 쿼리 지원
- 직렬화 포맷에 매직 넘버와 버전 검증을 포함하고, 디코딩 단계에서 길이, 패딩 비트, 샘플링 인덱스, 오버플로 한계, 단조성을 엄격히 검증
- `EliasFanoRef`로 직렬화 바이트를 직접 대여하며, 추가 메모리 할당 및 정렬 요구 사항 없음
- 순수 안전 Rust 구현, `unsafe` 제로

## 사용 예시

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST 블록 위치나 역색인 리스트와 같은 단조 비감소 오프셋 시퀀스 생성.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // 랜덤 액세스 및 후속 쿼리.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // 배치 랜덤 액세스.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // 직렬화 바이트에서 제로-복사 뷰를 직접 생성.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## 인터페이스 설명

- `EliasFano`：기반 저장소를 소유하는 인코딩/디코딩 구조로，`from_sorted`、`from_bytes`、`to_bytes`、`encode_to`、`as_ref`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`、`bytes`、`bits_per_entry`를 제공합니다
- `EliasFanoRef`：직렬화된 바이트 또는 `EliasFano`를 기반으로 하는 제로-카피 읽기 전용 뷰로，`from_bytes`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`을 제공합니다
- `Iter`：모든 수치를 순서대로 순회하는 이터레이터로，`Iterator`와 `ExactSizeIterator`를 구현합니다
- `Error`：인코딩 및 검증 실패 시 반환되는 오류 열거형으로，`Display`와 `core::error::Error`를 구현합니다
