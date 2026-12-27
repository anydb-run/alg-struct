## Avaliación do rendemento

O entorno de avaliación é Apple M2 Max; as medicións foron realizadas co perfil de configuración `bench` (optimizacións para ligazón completa activadas) e todas as rutas superaron a verificación determinista cunha pegada de controis consistente.

- Bytes da mostra orixinal: 427563 B, bytes despois da codificación: 137305 B (razón de compresión de 3,11)
- Tempo de compilación de `build`: 33.29 ns/entry
- Tempo de consulta puntual de `get`: 556.38 ns/op
- Tempo de localización de `seek`: 678.30 ns/op
- Tempo de percorrido secuencial de `iter`: 35.10 ns/entry
- Ruta vectorial de `common_prefix_len`: 21.62 ns/op
- Ruta escalar de `common_prefix_len`: 151.20 ns/op (aceleración de 6,99)
