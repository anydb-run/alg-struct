# loser_tree

Ett bibliotek med platta arrayer och förlorarträd för sammanfogning och komprimering i lagringsmotorer samt extern sortering i databaser, helt implementerat i säkert Rust med stöd för `no_std` och noll externa beroenden.

Jämfört med en traditionell binär heap, där varje uttag kräver upp till dubbelt så många logaritmiska jämförelser, minskar förlorarträdet antalet jämförelser per steg till `ceil(log2(k))`. Vid lika nycklar avgörs vinsten stabilt i stigande ordning efter strömnummer, vilket naturligt passar LSM-nivåprioriteringar och stabil SQL-sammanfogning.

## Funktioner

- Platt, sammanhängande arraylayout: endast en förlorarindexarray med storlek som är en potens av två underhålls, vilket ger utmärkt cache-lokalitet
- Stabil avgörandelogik: vid lika nycklar matas alltid den inmatningsström som har lägst nummer ut först
- Noll extra kopieringar vid utbyte: `replace_winner` slutför både uttag och påfyllning inom en genomkörning
- Noll `unsafe` och noll beroenden, med stöd för `no_std` plus `alloc`

## Användningsexempel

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

## Gränssnittsbeskrivning

- `LoserTree::with_ord`: konstruerar ett minsta-heap-förlorarträd baserat på `Ord`
- `LoserTree::new`: konstruerar ett förlorarträd baserat på en anpassad jämförelsefunktion
- `peek_winner`, `replace_winner`, `pop_winner`: visar, ersätter respektive tar bort den aktuella vinnaren
- `stream_len`, `is_empty`: anger antalet inmatningsströmmar respektive om alla strömmar har tömts
