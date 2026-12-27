## Avaliação de desempenho

O ambiente de avaliação é um Apple M2 Max, utilizando o perfil `bench` (otimização com linkagem completa ativada) em medições práticas; uma amostra de duzentas mil chaves passou pela verificação de bijeção completa e de consistência vetorial/escalar.

- Uso de espaço: 2,662 bits/chave
- Tempo de construção: 15,79 ms
- `index_hash` – consulta pontual: 4,91 ns/op
- `PtrMphRef::index_hash` – consulta de visualização sem cópia: 4,05 ns/op
- `index_batch` – consulta em lote vetorial: 3,68 ns/op
- `index_batch` – consulta em lote escalar: 3,78 ns/op (aceleração de 1,03×)
