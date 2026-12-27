# loser_tree

Bibliotheek voor een losertree op basis van een platte array, bestemd voor merge-compressie in opslagengines en externe sortering in databases, volledig veilig geïmplementeerd in Rust met `no_std`-ondersteuning en zonder externe afhankelijkheden.

In tegenstelling tot een traditionele binair heap, waarbij per dequeue tot aan het dubbele van het aantal bitniveaus aan vergelijkingen nodig is, reduceert de losertree het aantal vergelijkingen per stap tot `ceil(log2(k))` en beslist bij gelijke sleutels stabiel op basis van oplopende streamnummers, wat van nature aansluit bij de prioriteit van LSM-lagen en stabiele SQL-merges.

## Kenmerken

- Platte, aaneengesloten array-indeling: er wordt slechts één loser-indexarray van een macht van twee bijgehouden, met uitstekende cachelokaliteit
- Stabiele beslissingssemantiek: bij gelijke sleutels wordt altijd de invoerstream met het lagere nummer prioriteit gegeven
- Vervanging zonder extra kopieën: `replace_winner` voltooit zowel het uithalen als het aanvullen in één enkele replay
- Geen `unsafe` en geen afhankelijkheden, met `no_std` plus `alloc`

## Gebruiksvoorbeeld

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

## Interfacebeschrijving

- `LoserTree::with_ord`: bouwt een min-losertree op basis van `Ord`
- `LoserTree::new`: bouwt een losertree op basis van een aangepaste vergelijkingsfunctie
- `peek_winner`, `replace_winner`, `pop_winner`: bekijken, vervangen en verwijderen van de huidige winnaar
- `stream_len`, `is_empty`: het aantal invoerstreams en de uitgeputte-status opvragen
