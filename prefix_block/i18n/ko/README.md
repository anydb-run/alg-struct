# prefix_block

결정론적 재시작 지점 접두사 증분 정렬 블록 인코딩/디코딩 라이브러리로, `no_std` 및 제로 카피 빌로우 뷰를 지원합니다.

[eliasfano](https://crates.io/crates/eliasfano)로 재시작 지점의 바이트 오프셋을 압축 인덱싱하고, [fearless_simd](https://crates.io/crates/fearless_simd)로 인접 키의 공유 접두사 길이를 벡터 연산하여 계산하며, SST 데이터 블록 및 압축 객체 메타데이터 블록에 적합합니다.

${ ./bench.md }

## 기능

- 작성되는 키가 바이트 순서대로 증가하도록 엄격히 요구하며, 중복되거나 순서가 잘못된 키는 거부합니다.
- 재시작 간격에 따라 전체 키와 접두사 증분 접미사를 저장하고, 가변 길이 정수 인코딩을 결합하여 중복 접두사 오버헤드를 줄입니다.
- Elias-Fano 코딩으로 재시작 지점의 바이트 오프셋을 인코딩하고, 디코딩 측에서는 제로 카피 뷰를 통해 이진 탐색으로 위치를 결정합니다.
- 마지막에 마법 숫자, 버전, 예약 플래그 및 길이 검증을 포함하며, 잘리거나 손상되었거나 잘못된 레이아웃의 입력이 들어올 경우 오류를 반환하고 크래시를 유발하지 않습니다.
- `get`은 힙 할당 없이 조회하여 빌로우 값 슬라이스를 반환하며, 양방향 커서를 제공하여 순방향 및 역방향 순회를 지원합니다.
- 순수 안전 Rust 구현으로, `unsafe`를 전혀 사용하지 않습니다.

## 사용 예시

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // 바이트 순서대로 엄격히 증가하는 멀티테넌트 객체 키를 작성합니다.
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

  // 제로 카피로 검증하고 포인트 조회를 실행합니다.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // 목표값보다 크거나 같은 첫 번째 키를 찾은 뒤 큰 방향으로 순회합니다.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## 인터페이스 설명

- `DEFAULT_RESTART_INTERVAL`: 기본 재시작 지점 간격 상수
- `BlockBuilder`: 블록 빌더로, `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`를 제공합니다.
- `BlockRef`: 직렬화된 바이트 기반의 제로 카피 읽기 전용 뷰로, `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`를 제공합니다.
- `Cursor`: 양방향 커서로, `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`를 제공합니다.
- `common_prefix_len`: 벡터 명령어를 기반으로 두 바이트 슬라이스의 최장 공통 접두사 길이를 계산합니다.
- `Error`: 빌드 및 검증 실패 시 반환되는 오류 열거형으로, `Display`와 `core::error::Error`를 구현합니다.
