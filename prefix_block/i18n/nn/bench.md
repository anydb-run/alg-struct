## Yttingstest

Testmiljøet er Apple M2 Max, med `bench`-konfig (optimert for full samling) i faktisk testing. Alle stiar har identiske deterministiske fingeravtrykk.

- Rå prøvebyte: 427563 B, innkoderte byte: 137305 B (kompresjonsforhold 3,11 gonger)
- `build` byggetid: 33,29 ns/entry
- `get` lookup-tid: 556,38 ns/op
- `seek` posisjoneringstid: 678,30 ns/op
- `iter` sekvensiell iterasjonstid: 35,10 ns/entry
- `common_prefix_len` vektorsti: 21,62 ns/op
- `common_prefix_len` skalarsti: 151,20 ns/op (6,99 gonger raskare)
