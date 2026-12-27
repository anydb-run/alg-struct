## Evaluación de rendimiento

El entorno de evaluación es Apple M2 Max, con pruebas reales mediante el archivo de configuración `bench` (con optimización al activar el enlace completo). Una muestra de doscientas mil claves pasó la verificación completa de biyección y consistencia vectorial/escalar.

- Uso de espacio: 2.662 bits/clave
- Tiempo de construcción: 15.79 ms
- Consulta puntual con `index_hash`: 4.91 ns/op
- Consulta con vista sin copia de `PtrMphRef::index_hash`: 4.05 ns/op
- Consulta por lotes vectorial con `index_batch`: 3.68 ns/op
- Consulta por lotes escalar con `index_batch`: 3.78 ns/op (aceleración de 1.03 veces)
