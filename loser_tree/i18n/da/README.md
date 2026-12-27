# loser_tree

Et tabertræ-bibliotek med flade arrays til sammenføjning og komprimering i lagringsmotorer samt ekstern sortering i databaser, implementeret i Rust udelukkende med sikre konstruktioner, understøtter `no_std` og har nul eksterne afhængigheder.

Sammenlignet med traditionelle binære hobe, hvor hver fjernelse kræver op til 2·log(n) komparationer, reducerer tabertræet antallet af komparationer pr. trin til `ceil(log2(k))`. Ved ligeværdige nøgler afgøres sejren stabilt i stigende rækkefølge efter strømnummer, hvilket naturligt passer til LSM-lagprioriteter og stabil SQL-sammenføjning.

## Funktioner

- Fladt, sammenhængende arraylayout: Kun én taberindeksarray i potens-af-to-størrelse opretholdes, hvilket giver fremragende cache-lokalitet.
- Stabil afgørelsessemantik: Ved ligeværdige nøgler prioriteres altid den indstrømning med det laveste nummer.
- Udskiftning uden ekstra kopiering: `replace_winner` gennemfører både fjernelse og genopfyldning inden for én genafspilning.
- Nul `unsafe`-brug og nul afhængigheder; understøtter `no_std` plus `alloc`.

## Brugsdemo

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

## Grænsefladebeskrivelse

- `LoserTree::with_ord`: Konstruerer et min-tabertræ baseret på `Ord`.
- `LoserTree::new`: Konstruerer et tabertræ baseret på en brugerdefineret komparationsfunktion.
- `peek_winner`, `replace_winner`, `pop_winner`: Få vist, udskift og fjern den aktuelle vinder.
- `stream_len`, `is_empty`: Få antallet af indstrømninger og oplysning om, hvorvidt de er udtømt.
