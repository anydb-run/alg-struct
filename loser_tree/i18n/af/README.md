# loser_tree

'n Plat-array-verliesboombiblioteek vir samesmeltingskompressie in bergingsmotors en eksterne sortering van databasisse, in suwer veilige Rust geïmplementeer met `no_std`-ondersteuning en nul eksterne afhanklikhede.

In teenstelling met 'n konvensionele binêre hoop, waar elke uithaal in die slegste geval tot by twee keer die logaritmiese aantal vergelykings kan vereis, druk die verliesboom die aantal vergelykings per stap tot `ceil(log2(k))` en beslis stabiel volgens stygende stroomnommers wanneer sleutels gelyk is, wat natuurlik by LSM-vlakprioriteite en stabiele SQL-samesmeltings pas.

## Kenmerke

- Plat, aaneenlopende array-uitleg: handhaaf slegs een verliesboom-indeksarray van 'n mag-van-twee-grootte, met uitstekende kasjelokaliteit
- Stabiele beslissingssemantiek: by gelyke sleutels kry die invoerstroom met die kleiner nommer altyd voorkeur
- Geen ekstra kopieëring of vervanging nie: `replace_winner` voltooi die uithaal en opvulling binne 'n enkele herhaling
- Geen `unsafe` en geen afhanklikhede nie; ondersteun `no_std` saam met `alloc`

## Gebruiksdemonstrasie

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

## Koppelvlakopsomming

- `LoserTree::with_ord`: bou 'n minimum-verliesboom op grond van `Ord`
- `LoserTree::new`: bou 'n verliesboom op grond van 'n pasgemaakte vergelykingsfunksie
- `peek_winner`, `replace_winner`, `pop_winner`: ondersoek, vervang en haal die huidige wenner uit
- `stream_len`, `is_empty`: vra die aantal invoerstrome en die uitgeputte-status na
