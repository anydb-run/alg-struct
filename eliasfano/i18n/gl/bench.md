## Avaliación de rendemento

O entorno de avaliación é un Apple M2 Max, co perfil de configuración `bench` (optimización para ligazón completa activada) e en medicións reais; todas as trazas superaron a validación de pegada de resultados deterministas.

- Consumo de espazo: 6.48 bits/entrada (uns 9.88 veces menor ca o enteiro orixinal de 64 bits)
- Codificación vectorial de `from_sorted`: 2.41 ns/elemento
- Codificación escalar de `from_sorted`: 2.41 ns/elemento
- Lectura aleatoria de un único punto con `get`: 17.73 ns/op
- Lectura por lotes con `get_batch`: 20.00 ns/op
- Búsqueda do sucesor con `next_geq`: 50.11 ns/op
- Iteración secuencial con `iter`: 1.51 ns/elemento
