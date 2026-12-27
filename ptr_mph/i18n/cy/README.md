# ptr_mph

Llyfrgell hash perffaith lleiaf PtrHash ar gyfer casgliadau allweddau unigryw statig, sy’n cefnogi `no_std` a golwg benthyg heb gopïo, yn defnyddio [eliasfano](https://crates.io/crates/eliasfano) i wasgu ail-fapio gorgyffwrdd, yn darparu hash allweddau beit drwy [ihash](https://crates.io/crates/ihash), ac yn cyflymu cymysgu hash swp a chyfrifo gwerthoedd arweiniol gyda chymorth [fearless_simd](https://crates.io/crates/fearless_simd).

Addas ar gyfer mynegai geiriadur, tablau llwybro statig, a phlygnoedd allwedd-gwerth darllen-unig, lle mae defnydd isel o gof a lleoliad amser cyson yn cael eu ceisio.

${ ./bench.md }

## Nodweddion

- Defnyddir gwerth arweiniol lled sefydlog a strategaeth bwcedi gogwydd 60/30, gyda bwcedi mawr yn cael eu gosod yn gyntaf a gwaredu cwcw cyfyngedig ynghyd â hynny
- Mae slotiau gorgyffwrdd yn cael eu codio drwy [eliasfano](https://crates.io/crates/eliasfano) fel dilyniant monotonaidd anghynyddol, gan gefnogi ymholiadau benthyg heb gopïo
- Mae’r cyfnod adeiladu yn canfod hashiau dyblyg ac yn gwrthod mewnbwn, gan osgoi gwrthdaro distaw
- Mae’r fformat seilio yn cynnwys rhif hud a gwirio fersiwn; yn ystod y cam dadgodio, gwirir meysydd y pennawd, ffiniau hyd, ac amrediad gwerthoedd ail-fapio’n llym
- Darperir `PtrMphRef` i fenthyg bytau seilio yn uniongyrchol, heb angen dyrannu cof ychwanegol na gofynion aliniad
- Gweithrediad Rust diogel yn unig, dim `unsafe`

## Dangosiad defnydd

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Adeiladu tabl hash perffaith lleiaf ar sail casgliad o allweddau llinyn statig.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Gwirio bod pob allwedd yn cael ei mapio’n unigryw i slot o fewn 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Defnyddio SIMD i gymysgu mynegeion ymholiadau mewn swp.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Creu golwg heb gopïo yn uniongyrchol o bytau seilio.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Esboniad o’r rhyngwyneb

- `PtrMph`: Tabl hash perffaith lleiaf sy’n berchen ar y storfa waelodol, yn darparu `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: Golwg darllen-unig heb gopïo yn seiliedig ar bytau seilio neu `PtrMph`, yn darparu `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: Enwm gwall a ddychwelir pan fydd adeiladu a dadgodio yn methu, sy’n gweithredu `Display` a `core::error::Error`
