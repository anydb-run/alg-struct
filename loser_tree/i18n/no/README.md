# loser_tree

Et losertrø-bibliotek med flate arrayer for sammenføyingskompresjon i lagringsmotorer og ekstern sortering i databaser, implementert i fullstendig trygt Rust med støtte for `no_std` og null eksterne avhengigheter.

I motsetning til tradisjonelle binære hoper, der hver utkjøring krever opptil to ganger logaritmisk antall sammenligninger, komprimerer losertrær antall sammenligninger per trinn til `ceil(log2(k))`. Ved like nøkler avgjøres det stabilt i stigende rekkefølge etter strømnummer, noe som naturlig samsvarer med LSM-nivåprioritering og stabil SQL-sammenføyning.

## Funksjoner

- Flatt, sammenhengende arraylayout: vedlikeholder kun én loser-indeksarray med potensav-to-størrelse, med svært god cache-lokalitet
- Stabil avgjørelsessemantikk: ved like nøkler prioriteres alltid inndatastrømmen med lavere nummer
- Null ekstra kopiering ved utskifting: `replace_winner` fullfører utkjøring og påfylling i én enkelt gjenopptakspass
- Null `unsafe` og null avhengigheter, med støtte for `no_std` pluss `alloc`

## Brukseksempel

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

## Grensesnittbeskrivelse

- `LoserTree::with_ord`: bygger et minste-losertrø basert på `Ord`
- `LoserTree::new`: bygger et losertrø basert på en tilpasset sammenligningsfunksjon
- `peek_winner`、`replace_winner`、`pop_winner`：Se, erstatte og fjerne den gjeldende vinneren
- `stream_len`、`is_empty`：Sjekk inndatastrømmens lengde og om den er uttømt
