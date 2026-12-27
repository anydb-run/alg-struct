# loser_tree

Knjižnica ravne pobjedničke stablene strukture na temelju niza za spajanje i kompresiju u pohovnim mehanizmima te vanjsko sortiranje u bazama podataka, implementirana u potpuno sigurnom Rustu, s podrškom za `no_std` i bez vanjskih ovisnosti.

Nasuprot tradicionalnom binarnom gomili, pri kojem svako izbacivanje zahtijeva do dvostruko logaritamski broj usporedbi, pobjedničko stablo svaki korak smanjuje na `ceil(log2(k))` usporedbi, a pri jednakim ključevima stabilno određuje pobjednika uzlaznim redoslijedom brojeva tokova, što ga prirodno čini prikladnim za prioritetne razine LSM-a i stabilno spajanje u SQL-u.

## Značajke

- Ravan, neprekidni raspored u nizu: održava se samo jedan niz indeksa pobjedničkog stabla veličine stepena broja 2, s izvrsnom lokalnošću predmemoriranja
- Stabilna semantika određivanja pobjednika: pri jednakim ključevima uvijek se prvo ispisuje ulazni tok s manjim brojem
- Zamjena bez dodatnog kopiranja: `replace_winner` u jednom ponavljanju dovršava izbacivanje i popunjavanje praznina
- Bez `unsafe` i bez ovisnosti, podržani su `no_std` i `alloc`

## Primjer uporabe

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

## Opis sučelja

- `LoserTree::with_ord`: izgradnja minimalnog pobjedničkog stabla na temelju `Ord`
- `LoserTree::new`: izgradnja pobjedničkog stabla na temelju vlastite funkcije usporedbe
- `peek_winner`, `replace_winner`, `pop_winner`: pregled, zamjena i izbacivanje trenutnog pobjednika
- `stream_len`, `is_empty`: provjera broja ulaznih tokova i stanja iscrpljenosti
