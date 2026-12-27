# loser_tree

Eit bibliotek med flate vinnartrær for samanslåing og komprimering i lagringsmotorar og ekstern sortering i databasar, implementert i heilt trygt Rust med støtte for `no_std`, utan nokre eksterne avhengnader.

I staden for at tradisjonelle binære haugar krev opptil det dobbelte av logaritmiske samanlikningar ved kvart uttak, reduserer vinnartreet talet på samanlikningar per steg til `ceil(log2(k))` og avgjer stabilt til fordel for inndatastraumen med lågaste nummer når nøklane er like, noko som naturleg passar LSM-prioriteringa mellom nivåa og stabil SQL-samanslåing.

## Funksjonar

- Flat, samanhengande arrayoppsett: berre éin vinnarindeksarray med storleik lik ei potens av to blir halden ved lag, med svært god cache-lokalitet
- Stabil avgjeringssemantikk: ved like nøklar blir inndatastraumen med lågaste nummer alltid prioritert ved uttak
- Ut-skifting utan ekstra kopiering: `replace_winner` fullfører både uttak og påfylling innan éin gjenspeling
- Ingen `unsafe`-bruk og ingen avhengnader, støttar `no_std` kombinert med `alloc`

## Brukardøme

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

## Grensesnittskildring

- `LoserTree::with_ord`: konstruerer eit minste-vinnar-tre basert på `Ord`
- `LoserTree::new`: konstruerer eit vinnar-tre basert på ein tilpassa samanlikningsfunksjon
- `peek_winner`, `replace_winner`, `pop_winner`: ser på, byter ut og tek ut den noverande vinnaren
- `stream_len`, `is_empty`: spyr etter talet på inndatastraumar og om dei er tomme
