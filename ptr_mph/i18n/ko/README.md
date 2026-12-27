# ptr_mph

정적 고유 키 집합을 대상으로 하는 PtrHash 최소 완벽 해시 라이브러리입니다. `no_std`와 제로 복사 참조 뷰를 지원하며, [eliasfano](https://crates.io/crates/eliasfano)로 오버플로우 재매핑을 압축하고, [ihash](https://crates.io/crates/ihash)를 통해 바이트 키 해싱을 제공하며, [fearless_simd](https://crates.io/crates/fearless_simd)를 이용해 배치 해시 혼합 및 가이드 값 계산을 가속합니다.

사전 인덱싱, 정적 라우팅 테이블, 읽기 전용 키-값 스냅샷 등 낮은 메모리 사용량과 상수 시간 정위치를 추구하는 시나리오에 적합합니다.

${ ./bench.md }

## 기능

- 고정 폭 가이드 값과 60/30 편향 버킷 분할 전략을 채택하여 큰 버킷을 우선 배치하고, 경계 있는 쿠카부라 추방을 함께 적용합니다.
- 오버플로우 슬롯은 [eliasfano](https://crates.io/crates/eliasfano)를 통해 단조 비감소 시퀀스로 인코딩되며, 제로 복사 참조 조회를 지원합니다.
- 빌드 시 중복 해시를 감지하여 입력을 거부함으로써 묵시적 충돌을 방지합니다.
- 직렬화 형식은 마법 숫자와 버전 검증을 포함하며, 디코딩 단계에서 헤더 필드, 길이 경계 및 재매핑 값 범위를 엄격하게 검증합니다.
- `PtrMphRef`를 통해 직렬화된 바이트를 직접 참조할 수 있어 추가 메모리 할당이나 정렬 요건이 필요하지 않습니다.
- 순수 안전 Rust 구현으로 `unsafe`를 전혀 사용하지 않습니다.

## 사용 예시

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // 정적 문자열 키 집합을 기반으로 최소 완벽 해시 테이블을 구축합니다.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // 각 키가 0..len 범위 내 슬롯에 고유하게 매핑되는지 검증합니다.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD로 조회 인덱스를 배치 혼합합니다.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // 직렬화된 바이트에서 직접 제로 복사 뷰를 생성합니다.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## 인터페이스 설명

- `PtrMph`: 기본 저장을 소유하는 최소 완벽 해시 테이블로, `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`를 제공합니다.
- `PtrMphRef`: 직렬화된 바이트 또는 `PtrMph`를 기반으로 하는 제로 복사 읽기 전용 뷰로, `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`를 제공합니다.
- `Error`: 빌드 및 디코딩 실패 시 반환되는 오류 열거형으로, `Display`와 `core::error::Error`를 구현합니다.
