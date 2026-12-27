# flat_ht

데이터베이스 해시 조인, 해시 집계 및 중복 제거 연산자를 위한 벡터 탐색 플랫 해시 테이블 라이브러리입니다. 순수 안전 Rust로 구현되었으며 `no_std`를 지원합니다. [fearless_simd](https://crates.io/crates/fearless_simd)를 활용해 한 번에 16개의 제어 바이트를 병렬 매칭하고, 7비트 핑거프린트와 87.5% 최대 로드 팩터로 캐시 히트 밀도를 높입니다.

## 기능

- 16슬롯 벡터 제어 그룹: `match_byte`가 제어 바이트를 병렬로 필터링하여, 캐시 라인 한 번 읽기로 대부분 무효 탐색을 제외
- `FlatMultiMap`: 내장 임베디드 행 연결 리스트로 해시 슬롯별 로드 현황을 통계하며, 중복 키 편중으로 불필요한 확장이 발생하지 않고 32비트 인덱스 한도 초과 시 명시적 오류 반환
- `FlatGroupTable`: 해시 집계 및 중복 제거를 위해 연속 밀집 그룹 번호를 할당하며, 키 데이터는 외부 열형 저장소나 메모리 풀 버퍼에 그대로 유지되어 복사가 불필요
- `unsafe` 없는 구현으로 `no_std`와 `alloc` 지원

## 사용 예시

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // 해시 조인 구축 측 다중 값 맵으로, 중복 키와 null 행을 지원합니다.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // 해시 집계 및 중복 제거를 위한 연속 그룹 번호 테이블.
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

## 인터페이스 설명

- `FlatMultiMap` 및 `ChainIter`: 다중 값 행 연결 리스트 해시 테이블과 체이닝 반복자로 `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` 제공
- `FlatGroupTable`: 밀집 그룹 번호 해시 테이블로 `find`, `find_or_insert`, `clear` 제공
- `match_byte`: 16바이트 제어 그룹 벡터 매칭 함수
- `Error`: 인덱스 한도 초과 오류 열거형
