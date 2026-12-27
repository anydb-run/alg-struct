## 성능 평가

평가 환경은 Apple M2 Max이며, `bench` 구성 파일(전체 링크 활성화 시 최적화)으로 실측한 결과, 20만 키 샘플에 대해 완전 전단사 및 벡터/스칼라 일관성 검증을 통과했습니다.

- 공간 사용량: 2.662 bits/key
- 빌드 소요 시간: 15.79 ms
- `index_hash` 단일 포인트 쿼리: 4.91 ns/op
- `PtrMphRef::index_hash` 제로 카피 뷰 쿼리: 4.05 ns/op
- `index_batch` 벡터 배치 쿼리: 3.68 ns/op
- `index_batch` 스칼라 배치 쿼리: 3.78 ns/op(1.03배 가속)
