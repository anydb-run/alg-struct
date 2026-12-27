## Asesu perfformiad

Yr amgylchedd asesu yw Apple M2 Max, gan ddefnyddio'r ffeil gosodiadau `bench` (optimeiddiedig ar gyfer cysylltu llawn) ar gyfer mesuriadau gwirioneddol; mae pob llwybr wedi pasio gwirio canlyniadau pendant gyda phrintiau drwygylio cyson.

- Defnydd gofod: 6.48 bits/entry (tua 9.88 gwaith yn llai na'r cyfanrif gwreiddiol 64-bit)
- `from_sorted` codiad fector: 2.41 ns/item
- `from_sorted` codiad sgwlar: 2.41 ns/item
- `get` darlleniant un pwynt ar hap: 17.73 ns/op
- `get_batch` darlleniant bach: 20.00 ns/op
- `next_geq` canfod ollyngiwr: 50.11 ns/op
- `iter` iteriad trefnus: 1.51 ns/item
