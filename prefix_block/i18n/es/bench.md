## Evaluación de rendimiento

Entorno de evaluación: Apple M2 Max; pruebas reales con el archivo de configuración `bench` (optimización con enlace completo activado); todas las rutas coinciden en la huella de verificación determinista.

- Bytes del archivo original: 427563 B; bytes tras la codificación: 137305 B (relación de compresión de 3.11)
- Tiempo de construcción con `build`: 33.29 ns/entry
- Tiempo de consulta puntual con `get`: 556.38 ns/op
- Tiempo de localización con `seek`: 678.30 ns/op
- Tiempo de recorrido secuencial con `iter`: 35.10 ns/entry
- `common_prefix_len` en ruta vectorial: 21.62 ns/op
- `common_prefix_len` en ruta escalar: 151.20 ns/op (aceleración de 6.99 veces)
