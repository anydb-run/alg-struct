## Valutazione delle prestazioni

L'ambiente di valutazione è Apple M2 Max, con il file di configurazione `bench` (ottimizzazione con collegamento completo attivato). I test sono stati eseguiti su un campione di 200.000 chiavi, che ha superato la verifica completa di biiezione e coerenza vettoriale/scalare.

- Utilizzo dello spazio: 2,662 bit/chiave
- Tempo di costruzione: 15,79 ms
- Query singola su `index_hash`: 4,91 ns/op
- Query su vista zero-copy con `PtrMphRef::index_hash`: 4,05 ns/op
- Query batch vettoriale con `index_batch`: 3,68 ns/op
- Query batch scalare con `index_batch`: 3,78 ns/op (accelerazione di 1,03 volte)
