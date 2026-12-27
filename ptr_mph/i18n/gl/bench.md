## Avaliación do rendemento

A avaliación realizouse nun Apple M2 Max, empregando o perfil de configuración `bench` (con optimización activada para a ligazón completa) e probas reais; unha mostra de douscentos mil teclas superou a validación completa de biyección e consistencia vectorial/escalar.

- Consumo de espazo: 2.662 bits/key
- Tempo de construción: 15.79 ms
- `index_hash` Consulta puntual: 4.91 ns/op
- `PtrMphRef::index_hash` Consulta mediante vista sen copia: 4.05 ns/op
- `index_batch` Consulta por lotes vectorial: 3.68 ns/op
- `index_batch` Consulta por lotes escalar: 3.78 ns/op (aceleración de 1.03 veces)
