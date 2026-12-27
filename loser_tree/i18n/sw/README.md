# loser_tree

Maktaba ya mti wa washindwa wenye arai tambarare kwa ajili ya ushirikiano na ukoba wa injini za uhifadhi pamoja na urekebishaji nje wa hifadhidata, imetekelezwa kwa Rust salama safi ikisaidia `no_std`, bila utegemeo wowote wa nje.

Ikilinganishwa na heapi ya kawaida ya mbili ambapo kila kuondoa kipeo kunahitaji kulinganisha hadi mara mbili ya logariti, mti wa washindwa hupunguza idadi ya ulinganishaji katika kila hatua hadi `ceil(log2(k))`, na wakati fungu ziko sawa huchagua mshindi kwa uthabiti kwa mpangilio unaoongezeka wa nambari za mtiririko, hivyo huendana kiasili na upendeleo wa tabaka za LSM pamoja na ushirikiano thabiti wa SQL.

## Sifa

- Mpangilio wa arai tambarare na endelevu: hudumisha arai moja tu ya fahirisi za washindwa yenye ukubwa wa nguvu ya 2, ikitoa ubora bora wa ukaribu wa kumbukumbu
- Maana ya uchaguzi thabiti: katika hali za fungu sawa, mtiririko wa ingizo wenye nambari ndogo daima hupewa kipaumbele cha kutoa matokeo
- Kubadilisha bila nakala ziada: `replace_winner` hukamilisha kuondoa kipeo na kuziba nafasi ndani ya mzunguko mmoja wa uchezaji upya
- Haina `unsafe` wala kwingineyashirika, hikipatia `no_std` pamoja na `alloc`

## Onyesho la matumizi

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

## Maelezo ya kiolesura

- `LoserTree::with_ord`: kuunda mti wa washindwa wa kiwango cha chini kwa kutumia `Ord`
- `LoserTree::new`: kuunda mti wa washindwa kwa kutumia utofautishaji uliofafanuliwa na mtumiaji
- `peek_winner`, `replace_winner`, `pop_winner`: kuangalia, kubadilisha na kuondoa mshindi wa sasa
- `stream_len`, `is_empty`: kuangalia idadi ya mitiririko ya ingizo na hali ya kama yameisha
