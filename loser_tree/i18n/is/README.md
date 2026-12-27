# loser_tree

Taptré-efska með flötum array-lagningu fyrir samþjöppun í geymsluhylki og ytri sortun í gagnagrunnum, gerð í hreinu öryggis-Rust með `no_std`-stuðningi, án ytri háða.

Í samanburði við hefðbundið tvístakshlaup, þar sem hver úttekt getur krafist allt að 2·log₂(k) samanburðum, fækkar taptréið fjölda samanburða í hverju skrefi niður í `ceil(log2(k))`. Þegar lyklar eru jafn ákvarðar stöðugur sigurvegari út frá vaxandi raðnúmeri streymi, sem fellur náttúrulega að LSM-lagaskiptingu, forgangi og stöðugri SQL-samþjöppun.

## Eiginleikar

- Flöt samfelld array-lagning: aðeins eitt taptrésvísitöluröð af veldisstærð er haldið, sem tryggir framúrskarandi skyndiminni-nálgun
- Stöðug úrslitshégðun: þegar lyklar eru jafn gefur streymið með lægra raðnúmeri alltaf gildið fyrst
- Engin aukaafritun: `replace_winner` klárar bæði úttekt og fyllingu lausna sætis á einni endurspilan
- Engin `unsafe`-notkun og engin ytri háð; styður `no_std` ásamt `alloc`

## Notkunardæmi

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

## Skýring á viðmóti

- `LoserTree::with_ord`: býr til minnstu taptré út frá `Ord`
- `LoserTree::new`: býr til taptré út frá sérsniðinni samanburðarfalli
- `peek_winner`, `replace_winner`, `pop_winner`: skoða, skipta út og fjarlægja núverandi sigurvegara
- `stream_len`, `is_empty`: athuga fjölda inntakstreyma og hvort þau séu teygð út
