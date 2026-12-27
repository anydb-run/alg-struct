# loser_tree

스토리지 엔진 병합 압축 및 데이터베이스 외부 정렬을 위한 플랫 배열 루저 트리 라이브러리입니다. 순수 안전 Rust로 구현되었으며 `no_std`를 지원하고 외부 종속성이 전혀 없습니다.

기존 이진 힙은 dequeue마다 최대 2배의 로그 횟수만큼 비교가 필요한 반면, 루저 트리는 각 단계의 비교 횟수를 `ceil(log2(k))`로 줄이고 키가 동일할 경우 스트림 번호 오름차순으로 안정적으로 승자를 결정합니다. 이는 LSM 레벨 우선순위와 SQL 안정 병합에 자연스럽게 부합합니다.

## 특성

- 플랫 연속 배열 레이아웃: 거듭제곱 크기의 루저 인덱스 배열 하나만 유지하여 캐시 로컬리티 우수
- 안정적 승자 결정: 키가 동일한 경우 항상 번호가 더 작은 입력 스트림이 우선 출력
- 추가 복사 없는 교체: `replace_winner`가 한 번의 리플레이로 dequeue와 보전 완료
- `unsafe` 및 종속성 전혀 없으며 `no_std` + `alloc` 지원

## 사용 예시

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## 인터페이스 설명

- `LoserTree::with_ord`: `Ord` 기반 최소 루저 트리 생성
- `LoserTree::new`: 사용자 정의 비교 함수 기반 루저 트리 생성
- `peek_winner`、`replace_winner`、`pop_winner`: 현재 승자 조회·교체·팝아웃
- `stream_len`、`is_empty`: 입력 스트림 수 및 소진 상태 조회
