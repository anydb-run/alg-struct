# loser_tree

Lapos tömbökből épült vesztesfa-könyvtár a tárolómotorok merge-összeolvasztásához és az adatbázisok külső rendezéséhez; tisztán biztonságos Rust implementáció, `no_std` támogatással, nulla külső függőséggel.

A hagyományos bináris halomnak minden kivitel legfeljebb 2×log-számú összehasonlítást igényel, míg a vesztesfa lépésenkénti összehasonlításszámot `ceil(log2(k))`-ra csökkenti; az azonos kulcsok esetén az áramazonosító szerint növekvő sorrendben dönt, így természetesen illeszkedik az LSM-szintek prioritásához és a SQL-stabil összeolvasztáshoz.

## Jellemzök

- Lapos, összefüggő tömbelrendezés: egyetlen, 2-hatvány méretű vesztesindex-tömböt tart fenn, kiváló cache-lokalitással.
- Stabil döntési szabály: azonos kulcs esetén mindig a kisebb áramazonosítójú bemeneti áram kerül előbb kibocsátásra.
- Nulla felesleges másolásos csere: a `replace_winner` egyetlen visszatévesztés során lefutó kivételt és pótlást hajt végre.
- Nulla `unsafe`, nulla függőség; `no_std` + `alloc` támogatás.

## Használati példa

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

## Interfész leírása

- `LoserTree::with_ord`: `Ord`-alapú minimális vesztesfa építése.
- `LoserTree::new`: egyedi összehasonlító függvényen alapuló vesztesfa építése.
- `peek_winner`, `replace_winner`, `pop_winner`: az aktuális győztes megtekintése, cseréje és kivétele.
- `stream_len`, `is_empty`: a bemeneti áramok számának és az elfogyott állapot lekérdezése.
