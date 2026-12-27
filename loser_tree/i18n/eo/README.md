# loser_tree

Plata-vektora arbo-de-perantoj-biblioteko por kunfanda kunpremado de stokmotoroj kaj eksteraj ordigoj de datumbazoj, plene sekura Rust-implemento kun subteno por `no_std`, sen eksteraj dependecoj.

Kompare kun tradicia binara amaso, kie ĉiu eligo postulas ĝis dufoje logaritmajn komparojn, la arbo de perantoj redukta la komparojn por ĉiu paŝo al `ceil(log2(k))` kaj, kiam ŝlosiloj egalas, stabile solvas laŭ kreskanta fluonumero, nature kongrante kun la nivela prioritato de LSM kaj la stabila kunfanda ordigo en SQL.

## Trajtoj

- Plata, kontinua vektoraranĝo: oni prizorgas nur unu vektoron de perantindicoj kun grandeco potenco de du, kio donas bonegan kachececon
- Stabila venkosemantiko: kiam ŝlosiloj egalas, la eniga fluo kun pli malgranda numero ĉiam estas eligita unue
- Anstataŭigo sen kromaj kopioj: `replace_winner` plenumas eligon kaj relokadon ene de unu ripeto
- Nulaj `unsafe` kaj nulaj dependecoj; subtenas `no_std` plus `alloc`

## Ekzemplo de uzo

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

## Priskribo de la interfaĉo

- `LoserTree::with_ord`: konstruas minimuman arbon de perantoj surbaze de `Ord`
- `LoserTree::new`: konstruas arbon de perantoj surbaze de uzantdifinita kompara funkcio
- `peek_winner`, `replace_winner`, `pop_winner`: rigardas, anstataŭigas kaj eligas la nunan venkanton
- `stream_len`, `is_empty`: kontrolas la nombron de enigaj fluoj kaj ĉu ili ĉesiĝis
