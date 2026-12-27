## 성능 평가

평가 환경은 Apple M2 Max이며, `bench` 설정 파일(전체 링크 활성화 시 최적화)로 실측했으며, 모든 경로는 결정론적 결과 검증 지문으로 일치함을 확인했습니다.

- 공간 사용량: 6.48 bits/entry(64비트 원시 정수 대비 약 9.88배 축소)
- `from_sorted` 벡터 인코딩: 2.41 ns/item
- `from_sorted` 스칼라 인코딩: 2.41 ns/item
- `get` 임의 단일 포인트 읽기: 17.73 ns/op
- `get_batch` 배치 읽기: 20.00 ns/op
- `next_geq` 후속 요소 검색: 50.11 ns/op
- `iter` 순차 반복: 1.51 ns/item
