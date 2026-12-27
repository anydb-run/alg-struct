# loser_tree

Knjižnica ploščenega nizastega drevesa poražencev za združevalno stiskanje v shranjevalnih mehanizmih in zunanje razvrščanje v podatkovnih bazah; povsem varna implementacija v Rustu, ki podpira `no_std`, brez zunanjih odvisnosti.

V primerjavi z običajnim binarnim kupom, ki za vsako odstranitev zahteva največ dvakrat log2 primerjav, drevo poražencev število primerjav na korak zmanjša na `ceil(log2(k))` in ob enakih ključih stabilno določi zmagovalca po naraščajočem vrstnem redu tokov, kar se naravno ujema s prioritetami ravni LSM in stabilnim združevanjem v SQL.

## Značilnosti

- Ploščata zvezna ureditev nizov: vzdržuje se le ena indeksna vrsta poražencev, katere velikost je dvojkova potenca, kar zagotavlja odlično lokalnost predpomnilnika
- Stabilna semantika določanja zmagovalca: ob enakih ključih prednost vedno dobi tok z manjšo številko
- Zamenjava brez dodatnih kopij: `replace_winner` v enem ponovnem preigravanju dokonča odstranitev in zapolnitev mesta
- Brez `unsafe` in brez odvisnosti, podpira `no_std` skupaj z `alloc`

## Demonstracija uporabe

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

## Opis vmesnika

- `LoserTree::with_ord`: konstrukcija min-projega drevesa porazov na podlagi `Ord`
- `LoserTree::new`: konstrukcija drevesa porazov na podlagi uporabniške funkcije za primerjanje
- `peek_winner`, `replace_winner`, `pop_winner`: ogled, zamenjava in odstranitev trenutnega zmagovalca
- `stream_len`, `is_empty`: preverjanje števila vhodnih tokov in njihovega stanja izpraznitve
