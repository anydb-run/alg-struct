## Asesiad perfformiad

Yr amgylchedd profi yw Apple M2 Max, gan ddefnyddio'r ffeil gosodiadau `bench` (wed'i optimeiddio ar gyfer cysylltu llawn) mewn profion gwirioneddol; cafodd sampl 200,000 allwedd ei phrofi drwy wirio dwygyfeiriad cyflawn a chydgysondeb fector/scalar.

- Defnydd gofod: 2.662 bits/key
- Amser adeiladu: 15.79 ms
- Ymholiad un pwynt `index_hash`: 4.91 ns/op
- Ymholiad golwg sero-copi `PtrMphRef::index_hash`: 4.05 ns/op
- Ymholiad grŵp fector `index_batch`: 3.68 ns/op
- Ymholiad grŵp scalar `index_batch`: 3.78 ns/op (cyflymiad 1.03 gwaith)
