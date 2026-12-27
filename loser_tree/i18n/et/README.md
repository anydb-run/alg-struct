# loser_tree

Lame massiviga kaotanute puu teek salvestusmootori liitmise tihustamise ja andmebaasi välissorteerimise jaoks, puhtalt ohutu Rusti rakendus `no_std`-i toetusega, ilma väliste sõltuvusteta.

Erinevalt traditsioonilisest binäärikopast, kus iga väljund nõuab kuni kaks korda logaritmilise suurusega võrdlusi, surub kaotanute puu iga sammuga võrdluste arvu tasemele `ceil(log2(k))` ning võrdsete võtmete korral otsustab stabiilselt voogude numbri kasvava järjestuse põhjal, sobides loomulikult LSM-i tasemete prioriteetidega ja SQL-i stabiilse liitmise jaoks.

## Omadused

- Lame ja katkematu massiivi paigutus: hoitakse ainult ühte kahe astme suurusega kaotanute indeksi massiivi, suurepärane vahemälu lokaalsus
- Stabiilne viigistuse lahendamise semantika: võrdsete võtmete korral annab alati väiksema numbriga sisendvoog esimese väljundi
- Null täiendavat kopeerimist asendamisel: `replace_winner` teostab ühe taasesituse jooksul nii väljundi kui ka täiendamise
- Null `unsafe`-d ja null sõltuvusi, toetab `no_std`-i koos `alloc`-iga

## Kasutusnäide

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

## Liidese kirjeldus

- `LoserTree::with_ord`: konstrueerib `Ord` põhjal miinimumitipu kaotanute puu
- `LoserTree::new`: konstrueerib kohandatud võrdlusfunktsiooni põhjal kaotanute puu
- `peek_winner`, `replace_winner`, `pop_winner`: vaatavad, asendavad ja eemaldavad praeguse võitja
- `stream_len`, `is_empty`: küsivad sisendvoogude arvu ja tühjenemise olekut
