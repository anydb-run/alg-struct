## Rendimentaj testoj

La testa medio estas Apple M2 Max, per la `bench`-agordfajlo (optimumigita por plena ligado) reale mezurite; specimeno de ducent mil ŝlosiloj trapasis la kompletan bijektivan kaj vektoran/scalaran konsencan kontrolon.

- Spaca okupo: 2.662 bitoj/ŝlosilo
- Konstrua daŭro: 15.79 ms
- Unupunkta serĉo per `index_hash`: 4.91 ns/op
- Senkopia vida serĉo per `PtrMphRef::index_hash`: 4.05 ns/op
- Vektora amasa serĉo per `index_batch`: 3.68 ns/op
- Scalara amasa serĉo per `index_batch`: 3.78 ns/op (akcelo: 1.03-oble)
