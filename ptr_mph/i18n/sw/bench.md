## Ukaguzi wa Uthubutu

Mazingira ya upimaji ni Apple M2 Max, kwa kutumia faili ya mpangilio `bench` (inayopimwa kwa kuunganisha kamili) kwa upimaji halisi; sampuli ya kiungo 200,000 imekita kupitia bijection kamili na ukaguzi wa ulinganifu wa vekta/skala.

- Nafasi iliyotumika: bits 2.662/kiungo
- Muda wa kujenga: 15.79 ms
- `index_hash` utafutaji wa nukta moja: 4.91 ns/op
- `PtrMphRef::index_hash` utafutaji wa mtazamo isilikopishea: 4.05 ns/op
- `index_batch` utafutaji wa seti ya vekta: 3.68 ns/op
- `index_batch` utafutaji wa seti ya skala: 3.78 ns/op (kuongeza kasi mara 1.03)
