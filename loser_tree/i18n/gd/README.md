# loser_tree

Leabharlann chrainn-buailidh le rèiteachadh rèidh airson co-aonadh is brùthadh ann an einnseanan stòraidh agus òrdachadh taobh a-muigh stòran-dàta, air a choileanadh gu tur sàbhailte ann an Rust le taic do `no_std`, gun eisimeileachdan taobh a-muigh.

An coimeas ri bun-dà-ghreim traidiseanta, far am faod gach às-tharraing suas ri dà uair an àireamh de choimeasan-logaritmeach a dhèanamh, lùghdaicheas crann-buailidh na coimeasan gach ceum gu `ceil(log2(k))`, agus nuair a tha na klùichean co-ionann, cuiridh e riaghailt sheasmhach a rèir àireamh an t-srutha ann an òrdugh àrdachaidh, a' freagairt gu nàdarra ri prìomhachas ìrean LSM agus co-aonadh seasmhach SQL.

## Feartan

- Rèiteachadh rèidh leantainneach: chan eil ach aon array de chlàran-crainn-buailidh aig a bheil meud cumhachd-dà air a chumail suas, a' toirt seachad ionadailteachd tasgadan air leth math
- Ciall shùbailte ann an co-ionannachd: ann an suidheachaidhean le klùichean co-ionann, bidh an sruth a-steach aig a bheil an àireamh as lugha an-còmhnaidh air a thoirt a-mach an toiseach
- Gun lethbhreac a bharrachd: nì `replace_winner` às-tharraing agus làn-àiteachadh taobh a-staigh aon ath-chluich
- Gun `unsafe` no eisimeileachdan, a' toirt taic do `no_std` còmhla ri `alloc`

## Demo cleachdaidh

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

## Mìneachadh air na h-eadar-aghaidhean

- `LoserTree::with_ord`: cruthaich crann-buailidh beag-ìosal stèidhichte air `Ord`
- `LoserTree::new`: cruthaich crann-buailidh stèidhichte air gnìomh coimeasa a chaidh a dhèanamh gu sònraichte
- `peek_winner`, `replace_winner`, `pop_winner`: faic, cuir an àite, agus thoir a-mach am buannaiche làithreach
- `stream_len`, `is_empty`: faigh fiosrachadh mu àireamh nan sruthan a-steach agus an robh iad air an sguabadh a-mach
