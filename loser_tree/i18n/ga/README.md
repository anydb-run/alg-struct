# loser_tree

Leabharlann chrainne caillteanais le heagar cothrom le haghaidh comhcheangailt comhbrú ineall stórála agus eangailt sheachtrach bunachar sonraí; cur i bhfeidhm sábháilte glan Rust a thacaíonn le `no_std`, gan aon spleáchas seachtrach。

I gcomparáid le sáile dhépháirteacha thraidisiúnta a dhéanann suas le dhá oiread logaraim na méide gach uair a bhaintear eilimint, laghdaíonn crann caillteanais líon na gcomparáidí gach céim go `ceil(log2(k))`, agus nuair a bhíonn na eochracha cothrom, roghnaíonn sé an buaiteoir go cobhsaí de réir uimhir an tsreafa ag ardú, rud a oireann go nádúrtha d'ord tosaíochta leibhéil LSM agus do chomhcheangal cobhsaí SQL。

## Príomhthréithe

- Leagan amhail éadair chothroma leanúnacha: ní choinnítear ach aon eagar amháin d'innéacsanna caillteanais a bhfuil méid cumhachta aige, rud a thugann áitiúlacht taisce den scoth
- Seimiántachas bua cobhsaí: i gcásanna eochrach cothroma, roghnaíonn an sreabh ionchuir leis an uimhir is lú an t-eilimint i gcónaí
- Comhcheangal gan aon chóipeáil bhreise: déanann `replace_winner` an bhaint agus an fholmhú in aon athsheinm amháin
- Gan `unsafe` ná spleáchas ar bith; tacaíonn sé le `no_std` in aith le `alloc`

## Léirithe úsáide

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

## Sonraíocht comhéadain

- `LoserTree::with_ord`: cruthaigh crann caillteanais íochtair bunaithe ar `Ord`
- `LoserTree::new`: cruthaigh crann caillteanais bunaithe ar fheidhm chomparáide saincheaptha
- `peek_winner`, `replace_winner`, `pop_winner`: féach ar an mbuaiteoir reatha, cuir in áit é, agus bain é
- `stream_len`, `is_empty`: faigh amach líon na sreabh ionchuir agus an bhfuil siad ídithe
