# loser_tree

Biltegiratze-motorren fusio-konpresioan eta datu-baseen kanpo-sailkapenean erabiltzeko, multzo lauetan oinarritutako galdera-arbola-liburutegia; Rust garbi eta seguruz gauzatua, `no_std` babesten duena, eta kanpo-mendotasunik gabea.

Binario-erpile tradizionalak elementu bat kentzean gehienez 2·log₂(k) konparazio egiten dituenez, galdera-arbolak urrats bakoitzeko konparazio kopurua `ceil(log2(k))`-ra murrizten du; gainera, giltzak berdinak direnean, sarrera-fluxuen zenbakiaren goranzko ordenan irabazlea finko hautatzen du, eta hori berez dator bat LSM mailen lehentasunezko ordenarekin eta SQLen fusio egonkorrekin.

## Ezaugarriak

- Multzo lau eta jarraituen antolamendua: potentzia-tamainako galdera-indizeen multzo bakarra mantentzen du, eta cachearen lokalitate ona eskaintzen du
- Irabazlea finko hautatzeko semantika: giltza berdinak daudenean, zenbaki txikiagoko sarrera-fluxuak beti du lehentasuna irteeran
- Kopiatze gehigarririk gabe ordezkatzea: `replace_winner` funtzioak elementua kentzea eta lekua betetzea errepikapen bakar batean betetzen ditu
- `unsafe` erabilgaririk eta mendekorik gabea; `no_std` eta `alloc` babesten ditu

## Erabilera-adibidea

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

## Interfazearen azalpena

- `LoserTree::with_ord`: `Ord`-n oinarrituta, irabazle txikiena duen galdera-arbola bat eraikitzen du
- `LoserTree::new`: nahi adineko konparazio-funtzio baten bidez galdera-arbola bat eraikitzen du
- `peek_winner`, `replace_winner` eta `pop_winner`: uneko irabazlea ikusteko, ordezteko eta kentzeko
- `stream_len` eta `is_empty`: sarrera-fluxuen kopurua eta hutsik egotea jakiteko
