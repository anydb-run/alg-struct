## Tathmini ya utendaji

Mazingira ya tathmini ni Apple M2 Max; yamepimwa kwa kutumia faili ya usanidi ya `bench` (inayoboreshwa wakati viungo kamili vimefunguliwa), na njia zote zimepitia uthibitishaji wa uamuzi na alama za checksum zinalingana.

- Byte asili za sampuli: 427563 B, byte baada ya kunukuu: 137305 B (uwiano wa ukombozi mara 3.11)
- Wakati wa `build` kujenga: 33.29 ns/entry
- Wakati wa `get` kutafuta: 556.38 ns/op
- Wakati wa `seek` kuweka nafasi: 678.30 ns/op
- Wakati wa `iter` kuvuka kwa mpangilio: 35.10 ns/entry
- Njia ya vekta ya `common_prefix_len`: 21.62 ns/op
- Njia ya skeli ya `common_prefix_len`: 151.20 ns/op (kuongezeka kwa kasi mara 6.99)
