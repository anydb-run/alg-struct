# loser_tree

Knižnica plochého poľa stromu porazených pre slučovanie a kompresiu v ukladacích enginech a externé triedenie databáz; napísaná výlučne v bezpečnom Ruste, podporuje `no_std`, žiadne externé závislosti.

Oproti tradičnému binárnemu hromade, pri ktorom každé vybratie vyžaduje až dvojnásobok logaritmického počtu porovnaní, strom porazených obmedzuje počet porovnaní na krok na `ceil(log2(k))`. Pri rovnakých kľúčoch navyše stabilne rozhoduje v prospech vstupného toku s menším číslom, čo prirodzene zodpovedá priorite úrovní LSM aj stabilnému slučovaniu v SQL.

## Funkcie

- Ploché usporiadanie v spojitom poli: udržiava sa iba jedno pole indexov porazených s veľkosťou rovnou mocnine dvojky, čo poskytuje vynikajúcu lokalitu vyrovnávacej pamäte
- Stabilná semantika rozhodovania: pri rovnakých kľúčoch vždy uprednostňuje vstupný tok s menším číslom
- Nahrádzanie bez dodatočného kopírovania: `replace_winner` dokončí vybratie aj doplnenie počas jediného opakovania
- Žiadne `unsafe` ani závislosti, podpora `no_std` spolu s `alloc`

## Ukážka použitia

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

## Popis rozhrania

- `LoserTree::with_ord`: vytvorí minimálny strom porazených na základe `Ord`
- `LoserTree::new`: vytvorí strom porazených na základe používateľsky určenej funkcie porovnávania
- `peek_winner`, `replace_winner`, `pop_winner`: zobrazenie, nahradenie a vybratie aktuálneho víťaza
- `stream_len`, `is_empty`: overenie počtu vstupných tokov a stavu ich vyčerpania
