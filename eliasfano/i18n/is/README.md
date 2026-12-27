# eliasfano

Þjappað Elias-Fano-kóðunar- og afkóðunarritgerð fyrir einhala óvaxandi `u64`-raðir, með stuðningi við `no_std` og núllafritunar-lánssýn, auk þess sem hún nýtir [fearless_simd](https://crates.io/crates/fearless_simd) til að hraða hópafgreiningu og endurheimt lægsta og hæsta bita.

Hentar fyrir rúmfræðilega viðkvæmar skipaðar heiltalsraðir, svo sem vikiðvísi SST-blokkanna og öfugra listanna.

${ ./bench.md }

## Eiginleikar

- Bitþjappað lægsta-bitafylki í samþjöppun við einliða kóðað efsta-bitamynd, með rúmnotkun nálgandi upplýsingafræðilegt lágmark
- Reglulega sýnatökuvísir `select1` styðja slembilestur á föstum tíma og hraðalega leitingu að næsta stigi
- Röðunarsniðið inniheldur töframynstur og útgáfumerki; við afkóðun eru lengd, fyllingarbítar, sýnatökuvísir, yfirflæðismörk og einhala eiginleiki allir vandlega staðfestir
- `EliasFanoRef` býður upp á beint lán á röðuðum bytea án aukaminnisúthlutunar eða samræmingarkrafa
- Hrein örugg Rust-útfærsla, án nokkurs `unsafe`

## Notkunarforsíð

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Smíðaðu einhala óvaxandi vikiðraöð, til dæmis staðsetningar SST-blokkanna eða öfugra listanna.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Slembilestur og leiting að næsta stigi.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Hópslembilestur.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Smíðaðu núllafritunarsýn beint úr röðuðum bytea.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Skýring á viðmótum

- `EliasFano`: Afkóðunar- og kóðunarbygging með undirliggjandi geymslu, sem býður upp á `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` og `bits_per_entry`
- `EliasFanoRef`: Núllafritunar-lesa-aðeins-sýn byggð á röðuðum bytea eða `EliasFano`, sem býður upp á `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` og `max_val`
- `Iter`: Ítara sem fer í gegnum öll gildi í röð og uppfyllir `Iterator` og `ExactSizeIterator`
- `Error`: Villuupptalning sem skilað er þegar kóðun eða staðfesting bregst; uppfyllir `Display` og `core::error::Error`
