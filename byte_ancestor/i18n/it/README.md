# Indice dei prefissi a livello di byte

`PrefixIndex` crea snapshot immutabili per tabelle di routing e di sottoscrizione con accesso prevalentemente in lettura. Posiziona i rami adiacenti in intervalli di nodi consecutivi e conserva una sola copia dei percorsi comuni. Le ricerche seguono un unico percorso, senza allocare memoria né dipendere dalla codifica dei caratteri.

## Utilizzo

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` restituisce, in ordine crescente di lunghezza, il numero di byte del prefisso e un riferimento al valore. Per il routing vengono prima filtrate le voci scadute e poi selezionata l'ultima. Per le sottoscrizioni vengono conservate tutte le corrispondenze. Un prefisso vuoto corrisponde a qualsiasi chiave; in caso di prefissi duplicati viene preso l'ultimo valore, mentre più sottoscrittori con lo stesso prefisso devono essere prima raggruppati.

Durante la costruzione i dati vengono ordinati in modo stabile per byte e successivamente raggruppati in base ai prefissi comuni. Se durante una ricerca si incontra un nodo con un solo ramo o un nodo che copre tutti i possibili byte iniziali, la posizione viene individuata direttamente; per gli altri nodi si usa la ricerca binaria e si confronta l'intera etichetta. Il numero di rami è limitato dall'intervallo di valori di un singolo byte e il tempo di esecuzione cresce linearmente con la lunghezza della chiave. Gli aggiornamenti richiedono la ricostruzione dello snapshot; durante il passaggio è necessario riservare memoria contemporaneamente per l'indice vecchio, quello nuovo e il buffer di costruzione.
