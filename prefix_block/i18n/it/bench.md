## Valutazione delle prestazioni

L'ambiente di valutazione è Apple M2 Max; misurazioni effettuate con il file di configurazione `bench` (ottimizzazione per linking completo abilitata); tutti i percorsi hanno superato la verifica deterministica con impronte coerenti.

- Byte del campione originale: 427563 B, byte dopo la codifica: 137305 B (rapporto di compressione 3,11x)
- `build` tempo di compilazione: 33,29 ns/entry
- `get` tempo di query puntiforme: 556,38 ns/op
- `seek` tempo di localizzazione: 678,30 ns/op
- `iter` tempo di iterazione sequenziale: 35,10 ns/entry
- `common_prefix_len` percorso vettoriale: 21,62 ns/op
- `common_prefix_len` percorso scalare: 151,20 ns/op (accelerazione 6,99x)
