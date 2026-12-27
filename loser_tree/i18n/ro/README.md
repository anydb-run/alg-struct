# loser_tree

O bibliotecă de arbori ai învinșilor pe tablouri plate, destinată compresiei prin fuziune a motoarelor de stocare și sortării externe a bazelor de date, implementată integral în Rust sigur și compatibilă cu `no_std`, fără dependențe externe.

Spre deosebire de un heap binar tradițional, care necesită până la de două ori logaritmul numărului de elemente pentru fiecare extragere, arborele învinșilor reduce numărul de comparații la fiecare pas la `ceil(log2(k))` și, în caz de chei egale, stabilește un câștigător în mod stabil, în ordinea crescătoare a ID-urilor fluxurilor, fiind astfel potrivit în mod natural pentru prioritățile ierarhice LSM și fuziunile stabile din SQL.

## Caracteristici

- Aranjament pe tablou plat și continuu: menține un singur tablou de indici ai învinșilor de dimensiune putere a lui doi, oferind o localitate excelentă a cache-ului
- Semantica câștigului stabil: în cazurile cu chei egale, fluxul de intrare cu ID-ul mai mic este întotdeauna selectat pentru ieșire
- Înlocuire fără copiere suplimentară: `replace_winner` finalizează extragerea și completarea în cadrul unei singure retransmiteri
- Fără `unsafe` și fără dependențe, compatibil cu `no_std` plus `alloc`

## Exemplu de utilizare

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

## Descrierea interfețelor

- `LoserTree::with_ord`: construiește un arbore al învinșilor de tip min pe baza `Ord`
- `LoserTree::new`: construiește un arbore al învinșilor pe baza unei funcții de comparare personalizate
- `peek_winner`, `replace_winner`, `pop_winner`: vizualizează, înlocuiește și extrage câștigătorul curent
- `stream_len`, `is_empty`: interoghează numărul de fluxuri de intrare și starea de golire
