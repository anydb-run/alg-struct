## Valutazione delle prestazioni

L'ambiente di valutazione è Apple M2 Max, con test effettivi eseguiti tramite il file di configurazione `bench` (ottimizzazione abilitata in caso di collegamento completo); tutti i percorsi hanno superato la verifica di coerenza dell'impronta digitale tramite risultati deterministici.

- Occupazione di spazio: 6,48 bit/voce (riduzione di circa 9,88 volte rispetto all'intero originale a 64 bit)
- Codifica vettoriale `from_sorted`: 2,41 ns/elemento
- Codifica scalare `from_sorted`: 2,41 ns/elemento
- Lettura casuale di un singolo punto `get`: 17,73 ns/operazione
- Lettura in batch `get_batch`: 20,00 ns/operazione
- Ricerca del successore `next_geq`: 50,11 ns/operazione
- Iterazione sequenziale `iter`: 1,51 ns/elemento
