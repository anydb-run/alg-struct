# eliasfano

Kompaktná knižnica na kódovanie a dekódovanie monotónnych neustupujúcich postupností `u64`, ktorá podporuje `no_std` a požičiavanie pohľadov bez kopírovania a prostredníctvom [fearless_simd](https://crates.io/crates/fearless_simd) zrýchľuje hromadné rozdeľovanie a obnovovanie nižších a vyšších bitov.

Vhodná pre scenáre s citlivosťou na priestor, ako sú indexy posunov blokov SST či invertované zoznamy usporiadaných celočíselných postupností.

${ ./bench.md }

## Funkcionality

- Kombinované uloženie bitovo kompaktného poľa nižších bitov a bitovej mapy vyšších bitov s unárnym kódovaním, ktoré dosahuje priestorovú náročnosť blízku teoretickému dolnému limitu informačnej teórie
- Pravidelne vzorkovaný index `select1`, ktorý umožňuje náhodný prístup s konštantným časom a rýchle vyhľadávanie nasledovníkov
- Sekvenčný formát obsahuje magické číslo a kontrolu verzie; dekódovanie prísne overuje dĺžku, výplňové bity, vzorkovaný index, hranice pretečenia a monotónnosť
- Poskytuje `EliasFanoRef` na priame požičiavanie sekvenčných bajtov bez dodatočnej alokácie pamäte a požiadaviek na zarovnanie
- Čisto bezpečná implementácia v Ruste, bez použitia `unsafe`

## Ukážka použitia

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Vytvorte monotónnu neustupujúcu postupnosť posunov, napríklad polohy blokov SST alebo invertovaný zoznam.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Náhodný prístup a vyhľadávanie nasledovníkov.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Hromadný náhodný prístup.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Vytvorte pohľad bez kopírovania priamo zo sekvenčných bajtov.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Popis rozhraní

- `EliasFano`: Dekódovacia a kódovacia štruktúra s vlastným uložením, ktorá poskytuje `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` a `bits_per_entry`
- `EliasFanoRef`: Pohľad iba na čítanie bez kopírovania založený na sekvenčných bajtoch alebo `EliasFano`, ktorý poskytuje `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` a `max_val`
- `Iter`: Iterátor prechádzajúci postupne všetkými hodnotami, ktorý implementuje `Iterator` a `ExactSizeIterator`
- `Error`: Výčet chýb vracaný pri zlyhaní kódovania alebo overovania, ktorý implementuje `Display` a `core::error::Error`
