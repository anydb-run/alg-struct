# loser_tree

Plochý strom prohrávajících na poli, určený pro slučovací kompresi storage enginů a vnější řazení databází, v čistém bezpečném Rustu s podporou `no_std`, bez externích závislostí.

Na rozdíl od tradiční binární hromady, kde každé vyjmutí vyžaduje až dvojnásobný počet srovnání, strom prohrávajících sníží počet srovnání za krok na `ceil(log2(k))` a při shodných klíčích stabilně rozhoduje podle vzestupného pořadí čísel proudů, což přirozeně odpovídá prioritě LSM vrstev a stabilnímu sloučení SQL.

## Vlastnosti

- Plochá souvislá pole: udržuje se pouze jedno pole indexů prohrávajících o velikosti mocniny dvou, s vynikající lokalitou cache
- Stabilní sémantika rozhodování: při shodných klíčích vždy vyhraje vstupní proud s menším číslem
- Nulové dodatečné kopie: `replace_winner` dokončí vyjmutí a doplnění v jediném průchodu
- Nulové `unsafe`, nulové závislosti, podpora `no_std` a `alloc`

## Ukázka použití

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

## Popis rozhraní

- `LoserTree::with_ord`: vytvoří strom prohrávajících s minimem na bázi `Ord`
- `LoserTree::new`: vytvoří strom prohrávajících na bázi vlastního srovacího průběhu
- `peek_winner`, `replace_winner`, `pop_winner`: zobrazení, nahrazení a vyjmutí aktuálního vítěze
- `stream_len`, `is_empty`: dotaz na počet vstupních proudů a stav vyčerpání
