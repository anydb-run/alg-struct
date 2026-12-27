## Veiktspējas novērtējums

Novērtējums veikts uz Apple M2 Max, izmantojot `bench` konfigurācijas failu (optimizācija pilnās saites režīmā). Visu ceļu deterministiskie pārbaudes paraksti atbilst.

- Sākotnējā parauga izmērs: 427563 B; pēc kodēšanas: 137305 B (saspiedes koeficients 3,11 reizes)
- `build` uzbūves laiks: 33,29 ns/entry
- `get` punktu meklēšanas laiks: 556,38 ns/op
- `seek` pozicionēšanas laiks: 678,30 ns/op
- `iter` secīgas iterācijas laiks: 35,10 ns/entry
- `common_prefix_len` vektoru ceļš: 21,62 ns/op
- `common_prefix_len` skalārais ceļš: 151,20 ns/op (paātrinājums 6,99 reizes)
