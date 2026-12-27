## Evaluación de rendimiento

El entorno de evaluación es Apple M2 Max, con pruebas reales usando el archivo de configuración `bench` (optimizado para enlace completo). Todas las rutas han pasado la verificación de consistencia de huellas de resultados determinísticos.

- Ocupación de espacio: 6.48 bits/entrada (aprox. 9.88 veces menor respecto al entero original de 64 bits)
- Codificación vectorial `from_sorted`: 2.41 ns/elemento
- Codificación escalar `from_sorted`: 2.41 ns/elemento
- Lectura aleatoria de un solo punto `get`: 17.73 ns/op
- Lectura por lotes `get_batch`: 20.00 ns/op
- Búsqueda del sucesor `next_geq`: 50.11 ns/op
- Iteración secuencial `iter`: 1.51 ns/elemento
