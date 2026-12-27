# ptr_mph

PtrHash lágmarksfullkominn hásunarbók fyrir stöðugt safn einstakra lykla. Styður `no_std` og núllafritunarlánssýn. Notar [eliasfano](https://crates.io/crates/eliasfano) til að þjappa yfirlífunarendurvarpani, veitir hásun fyrir bætalykla með [ihash](https://crates.io/crates/ihash) og nýtir [fearless_simd](https://crates.io/crates/fearless_simd) til að flýta fyrir hópblöndun hásuna og útreikningi leiðslugilda.

Hentar fyrir orðabókavísunir, stöðugar leiðslutöflur, óbreytanlegar lykil-gildi-myndavarnir og önnur viðfangsefni sem krefjast lítillar minnisnotkunar og staðsetningar í föstum tíma.

${ ./bench.md }

## Eiginleikar

- Notar leiðslugildi með föstu bitabreidd og 60/30 hallaða flokkunaraðferð þar sem stórir flokkar eru settir á undan og takmarkaður cuckoo-útrekstri er beitt
- Yfirlífunarslotar eru kóðuð með [eliasfano](https://crates.io/crates/eliasfano) sem vaxandi röð og styðja núllafritunarlán fyrir fyrirspurnir
- Við smíði er greint eftir endurtekninni hásun og inntaki hafnað til að koma í veg fyrir hljóðlausa árekstra
- Rithyggjan inniheldur töframynstur og útgáfutölur; við afkóðun eru hausreitir, lengdarmörk og gildisvið endurvarparinnu staðfest með ströngum hætti
- Veitir `PtrMphRef` til að lána rithyggjuna beint, án viðbótarminnisúthlutunar eða samræmingarkrafna
- Hrein og öryggisleg Rust-útfærsla, án nokkurs `unsafe`

## Notkunardæmi

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Smíðum lágmarksfullkomna hásunartöflu út frá stöðugu safni strengjalykla.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Staðfestum að hver lykill sé einstaklega varpaður á slot í 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Notum SIMD til að blanda fyrirspurnavísunum í hópum.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Smíðum núllafritunarsýn beint úr rithyggju.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Skýring á viðmótum

- `PtrMph`: Lágmarksfullkomin hásunartafla með undirliggjandi geymslu sem býður upp á `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` og `as_ref`
- `PtrMphRef`: Núllafritunarlæs sýn byggð á rithyggju eða `PtrMph`, sem býður upp á `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` og `is_empty`
- `Error`: Villuupptalning sem skilað er þegar smíði eða afkóðun mistekst; hún útfærir `Display` og `core::error::Error`
