# loser_tree

Llyfrgell coed colli ar restr ffleth ar gyfer cywasgu cyfuno injan storio a threfnu allanol databâsys; gweithrediant Rust diogel pur sy'n cefnogi `no_std`, dim dibyniaethau allanol.

O'i gymharu â choet binareg traddodiadol sydd angen hyd at ddwywaith y nifer logarithmig o gymariadau fesul gollwng o'r ci, mae'r coed colli yn cywasgu nifer o gymariadau fesul cam i `ceil(log2(k))`, ac wrth i allweddau fod yn gyfartal, mae'n penderfynu'n sefydlog yn ôl rhif y llif mewn trefn goddiweddol, gan gyfateb â blaenoriaeth haenau LSM a chyfateb sefydlog SQL.

## Nodweddion

- Trefniant rhestr ffleth dilydan: dim ond un rhestr ffiniau colli o faint pŵer yn cael ei chadw, lleoldeb cwyrtod wynt
- Semegoleg penderfyniad sefydlog: mewn achosion allwedd gyfartal, mae'r llif mewn gyda'r rhif llai bob amser yn cael ei allyrru'n flaenorol
- Dim copi ychwanegiad am newid: mae `replace_winner` yn cwblhau gollwng o'r ci a hadleoli mewn un ail-ddarlledu
- Dim `unsafe` a dim dibyniaethau, cefnogaeth `no_std` ynghyd â `alloc`

## Arddangos defnydd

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

## Disgrifiad rhyngwyneb

- `LoserTree::with_ord`: adeiladu coed colli bach-min ar sail `Ord`
- `LoserTree::new`: adeiladu coed colli ar sail ffwythiant cymharu addasol
- `peek_winner`, `replace_winner`, `pop_winner`: gweld, newid a gollwng yr enillydd cyfredol
- `stream_len`, `is_empty`: ymchwilio nifer o lifoedd mewn a sefyllfa gwanwyn
