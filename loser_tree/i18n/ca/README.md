# loser_tree

Una biblioteca d'arbres perdedors amb array pla per a la compressió per fusió dels motors d'emmagatzematge i l'ordenació externa de bases de dades, implementada íntegrament en Rust segur i compatible amb `no_std`, sense dependències externes.

En comparació amb els heaps binaris tradicionals, que requereixen fins a dues vegades el logaritme de comparacions per extracció, els arbres perdedors redueixen el nombre de comparacions per pas a `ceil(log2(k))` i, en cas de claus iguals, resolen l'empat de manera estable segons l'ordre creixent dels identificadors de flux, cosa que s'ajusta de manera natural a la prioritat jeràrquica de LSM i a la fusió estable de SQL.

## Característiques

- Disposició en array pla i contigu: només es manté un únic array d'índexs perdedors de mida potència de dos, amb excel·lent localitat de memòria cau.
- Semàntica d'empat estable: en cas de claus iguals, el flux d'entrada amb l'identificador més petit sempre té prioritat d'expulsió.
- Substitució sense còpies addicionals: `replace_winner` completa tant l'extracció com la reposició dins d'una única reproducció.
- Zero `unsafe` i zero dependències; compatible amb `no_std` i `alloc`.

## Exemple d'ús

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

## Documentació de la interfície

- `LoserTree::with_ord`: construeix un arbre perdedor mínim basat en `Ord`.
- `LoserTree::new`: construeix un arbre perdedor mitjançant una funció de comparació personalitzada.
- `peek_winner`, `replace_winner` i `pop_winner`: consulten, substitueixen i eliminen el guanyador actual.
- `stream_len` i `is_empty`: consulten el nombre de fluxes d'entrada i si s'han esgotat.
