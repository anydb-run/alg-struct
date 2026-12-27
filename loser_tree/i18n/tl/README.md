# loser_tree

Isang flat array loser tree library para sa merge compression ng storage engine at external sorting ng database, isang purong safe na implementasyon sa Rust na sumusuporta sa `no_std`, walang external dependency.

Kumpara sa tradisyonal na binary heap, na nangangailangan ng hanggang dalawang beses na logarithmic na paghahambing sa bawat dequeue, binabawasan ng loser tree ang bilang ng paghahambing sa bawat hakbang sa `ceil(log2(k))`. Kapag magkapareho ang mga key, ginagamit nito ang pataas na pagkakasunod-sunod ng stream ID para sa stable na pagpapasya, kaya natural itong angkop sa LSM-level priority at stable merge ng SQL.

## Mga Tampok

- Flat at tuloy-tuloy na layout ng array: Isang array lang ng mga loser index na may laki na power of two ang pinapanatili, na nagbibigay ng napakahusay na cache locality.
- Stable na semantika sa pagpapasya: Sa mga kaso ng magkaparehong key, palaging uunahing i-output ang input stream na may mas maliit na ID.
- Walang karagdagang copy dahil sa `replace_winner`: Sa loob ng isang replay, isinasagawa nito ang dequeue at pagpapalit ng posisyon.
- Walang `unsafe` at walang dependency; sumusuporta sa `no_std` kasama ang `alloc`.

## Halimbawa ng Paggamit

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

## Paliwanag sa Interface

- `LoserTree::with_ord`: Bumuo ng isang min-heap loser tree batay sa `Ord`.
- `LoserTree::new`: Bumuo ng loser tree gamit ang isang custom na comparison function.
- `peek_winner`, `replace_winner`, `pop_winner`: Tingnan, palitan, at alisin ang kasalukuyang winner.
- `stream_len`, `is_empty`: Suriin ang bilang ng mga input stream at kung naubos na ang mga ito.
