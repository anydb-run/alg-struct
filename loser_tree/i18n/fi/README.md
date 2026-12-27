# loser_tree

Flat-array-pohjainen häviäjäpuukirjasto tallennusmoottorien yhdistelykompressiota ja tietokantojen ulkoista lajittelua varten; puhtaan turvallisen Rust-toteutus, joka tukee `no_std`-ympäristöä ja jolla ei ole ulkoisia riippuvuuksia.

Vaihdossa perinteiseen binääri-kekkoon, jossa jokainen poisto vaatii enintään kaksinkertaisen logaritmin verran vertailuja, häviäjäpuu supistaa vertailujen määrän per askel arvoon `ceil(log2(k))` ja ratkaisee samansuuruisten avainten tapauksessa stabiilisti syöttövirran numeron kasvavassa järjestyksessä, mikä sopii luontevasti sekä LSM-tasojen priorisointiin että SQL:n stabiiliin yhdistelylajitteluun.

## Ominaisuudet

- Yhtenäinen tasainen taulukkoasettelu: ylläpidetään vain yhtä kahden potenssin suuruista häviäjäindeksitaulukkoa, mikä takaa erinomaisen välimuistin paikallisuuden
- Stabiili ratkaisusemantiikka: samansuuruisten avainten tapauksessa pienemmän numeron omaava syöttövirta poimitaan aina ensiksi
- Korvaus ilman ylimääräisiä kopioita: `replace_winner` hoitaa poiston ja täyttämisen yhdessä toistossa
- Nolla `unsafe`-kohtia ja nolla riippuvuuksia, tukee `no_std`:aa ja `alloc`:ia

## Käyttöesimerkki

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

## Rajapinnan kuvaukset

- `LoserTree::with_ord`: Rakentaa min-häviäjäpuun `Ord`:n perusteella
- `LoserTree::new`: Rakentaa häviäjäpuun mukautetun vertailufunktion perusteella
- `peek_winner`, `replace_winner`, `pop_winner`: Tarkastele, korvaa ja poista nykyinen voittaja
- `stream_len`, `is_empty`: Syöttövirtojen lukumäärän ja tyhjenemistilan kysely
