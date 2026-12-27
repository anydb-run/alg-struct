# loser_tree

Plakana masīva zaudētāju koka bibliotēka glabāšanas dzinēju apvienošanai un saspiešanai un datubāzu ārējai kārtošanai; pilnīgi droša Rust implementācija ar `no_std` atbalstu un bez ārējām atkarībām.

Salīdzinājumā ar tradicionālo bināro kaudzi, kurā ikreiz izņemot elementu ir nepieciešami līdz pat divreiz vairāk logaritmisku salīdzinājumu, zaudētāju koks katrā solī samazina salīdzinājumu skaitu līdz `ceil(log2(k))`, un pie vienādiem atslēgiem stabilā veidā uzvaru piešķir plūsmai ar mazāku numuru, tādējādi dabiski atbilstot LSM slāņu prioritātēm un SQL stabilajai apvienošanai.

## Iespējas

- Plakans, nepārtraukts masīva izkārtojums: tiek uzturēts tikai viens 2 pakāpes lieluma zaudētāju indeksu masīvs, nodrošinot izcilu kešatmiņas lokalitāti
- Stabila uzvaras noteikšanas semantika: pie vienādiem atslēgiem vienmēr prioritāti iegūst ievades plūsma ar mazāku numuru
- Nulles papildu kopēšanas aizstāšana: `replace_winner` vienas atkārtošanas laikā pabeidz gan elementa izņemšanu, gan tukšās vietas aizpildīšanu
- Nulles `unsafe` lietojumi un nulles atkarības, atbalsta `no_std` kopā ar `alloc`

## Lietošanas piemērs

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

## Saskarnes apraksts

- `LoserTree::with_ord`: izveido minimālo zaudētāju koku, pamatojoties uz `Ord`
- `LoserTree::new`: izveido zaudētāju koku, pamatojoties uz lietotāja definētu salīdzināšanas funkciju
- `peek_winner`, `replace_winner`, `pop_winner`: apskata, aizstāj un izņem pašreizējo uzvarētāju
- `stream_len`, `is_empty`: nosaka ievades plūsmu skaitu un tukšuma stāvokli
