# loser_tree

Plokščio masyvo pralaimėtojų medžio biblioteka, skirta saugojimo variklių sujungimo suspaudimui ir duomenų bazių išoriniam rikiavimui; visiškai saugus „Rust" įgyvendinimas, palaikantis `no_std`, be jokių išorinių priklausomybių.

Skirtingai nei tradiciniame dvejetainiame krūve, kur išėmimui reikalingas iki dvigubai didesnis logaritminis palyginimų skaičius, pralaimėtojų medis kiekvieno žingsnio palyginimus sumažina iki `ceil(log2(k))`, o raktinėms reikšmėms susivertus stabiliai nugalėtoją parenka pagal didėjančią srauto numeriaciją. Dėl to jis natūraliai atitinka LSM lygmenų prioritetus ir stabilų SQL sujungimą.

## Savybės

- Plokščiojo nuoseklaus masyvo išdėstymas: palaikomas tik vienas 2 laipsnio dydžio pralaimėtojų indeksų masyvas, užtikrinantis puikų talpyklos lokalumą
- Stabilus nugalėtojo pasirinkimas: raktinėms reikšmėms susivertus visada pirmiausia išvedamas mažesnio numerio įvesties srautas
- Pakeitimas be papildomo kopijavimo: `replace_winner` per vieną atkūrimą atlieka ir išėmimą, ir vietos papildymą
- Be `unsafe` ir be priklausomybių; palaikomas `no_std` kartu su `alloc`

## Naudojimo pavyzdys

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

## Sąsajos aprašymas

- `LoserTree::with_ord`: sukuria mažiausio elemento pralaimėtojų medį pagal `Ord`
- `LoserTree::new`: sukuria pralaimėtojų medį pagal pasirinktą palyginimo funkciją
- `peek_winner`, `replace_winner`, `pop_winner`: peržiūri, pakeičia ir išima dabartinį nugalėtoją
- `stream_len`, `is_empty`: gauna įvesties srautų skaičių ir patikrina jų išsekimo būseną
