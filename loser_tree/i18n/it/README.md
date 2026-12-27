# loser_tree

Libreria per albero dei perdenti a array piatto, progettata per la compressione tramite fusione nei motori di archiviazione e per l'ordinamento esterno nei database. Implementazione in Rust puramente sicura con supporto a `no_std` e zero dipendenze esterne.

A differenza dell'heap binario tradizionale, che richiede fino a due volte il logaritmo del numero di elementi per ogni estrazione, l'albero dei perdenti riduce i confronti per passo a `ceil(log2(k))` e, in caso di chiavi uguali, stabilisce una vittoria stabile ordinando per numero di stream crescente: un adattamento naturale alla priorità dei livelli LSM e alla fusione stabile SQL.

## Caratteristiche

- Disposizione in array piatto e contiguo: si gestisce un unico array di indici dei perdenti di dimensione pari a una potenza di due, con eccellente località della cache
- Semantica di vittoria stabile: in caso di chiavi uguali, lo stream di input con il numero più basso ha sempre la priorità nell'output
- Sostituzione senza copie aggiuntive: `replace_winner` completa estrazione e riempimento del vuoto in una singola riproduzione
- Zero `unsafe` e zero dipendenze, con supporto a `no_std` più `alloc`

## Esempio d'uso

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## Descrizione delle interfacce

- `LoserTree::with_ord`: costruisce un albero dei perdenti min-heap basato su `Ord`
- `LoserTree::new`: costruisce un albero dei perdenti basato su una funzione di confronto personalizzata
- `peek_winner`, `replace_winner`, `pop_winner`: visualizzano, sostituiscono ed estraggono il vincitore corrente
- `stream_len`, `is_empty`: restituiscono il numero di stream di input e lo stato di esaurimento
