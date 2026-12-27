# loser_tree

Bibliotekë për pemën e humbësve me varg të rrafshët, e drejtuar për bashkimin dhe kompresimin në motorin e ruajtjes si dhe renditjen e jashtme të bazës së të dhënave, zbatim i pastër në Rust të sigurt me mbështetje për `no_std`, pa asnjë varësi të jashtme

Krahasuar me grumbullin binar tradicional, ku çdo nxjerrje nga radha kërkon deri në dyfishin e numrit logaritmik të krahasimeve, pema e humbësve i kompreson krahasimet për çdo hap në `ceil(log2(k))` dhe, kur çelësat janë të barabartë, zgjidh me qëndrueshmëri sipas numrit rritës të rrjedhës, duke u përshtatur natyrshëm me prioritetin e niveleve LSM dhe me bashkimin e qëndrueshëm në SQL

## Karakteristikat

- Organizim me varg të rrafshët dhe të vazhdueshëm: mirëmbahet vetëm një varg i vetëm i indeksive të humbësve me madhësi fuqi e dytë, me lokalitet të shkëlqyer të keshës
- Semantika e zgjedhjes së qëndrueshme: në rastin e çelësve të barabartë, rrjedha hyrëse me numër më të vogël dal gjithmonë e para
- Zëvendësim pa asnjë kopje shtesë: `replace_winner` përfundon nxjerrjen dhe plotësimin brenda një rishikimi të vetëm
- Pa `unsafe` dhe pa varësi, me mbështetje për `no_std` dhe `alloc`

## Demonstrim përdorimi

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

## Përshkrimi i ndërfaqes

- `LoserTree::with_ord`: Ndërtim i pemës së humbësve me minimum në majë bazuar në `Ord`
- `LoserTree::new`: Ndërtim i pemës së humbësve duke përdorur një funksion krahasimi të personalizuar
- `peek_winner`, `replace_winner`, `pop_winner`: Shikimi, zëvendësimi dhe nxjerrja e fituesit aktual
- `stream_len`, `is_empty`: Kontrollimi i numrit të rrjedhave hyrëse dhe i gjendjes së shterimit
