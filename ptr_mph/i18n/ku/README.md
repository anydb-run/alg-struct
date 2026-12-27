# ptr_mph

Pirtûkxaneya PtrHash a herî baş a heshkirinê ji bo berheva mifteyên yekta yên statîk e; piştgirî dide `no_std` û dîtinên deynkirî yên bê-koşandin, [eliasfano](https://crates.io/crates/eliasfano) ji bo kompresyona nexşandina zêdebûnê bi kar tîne, bi [ihash](https://crates.io/crates/ihash) heshkirina mifteyên byteyan peyda dike û bi [fearless_simd](https://crates.io/crates/fearless_simd) heshkirina komî ya tevlihevkirinê û hesabkirina nirxên rêberiyê bilez dike.

Ji bo senaryoyên wekî nîşanderên lîsteyên peyvan, tabloyên rêya statîk û wêneyên mifte-nirx ên tenê-xwendinê, ku kêmkirina bikaranîna bîranînê û dîtina di dema sabît de armanc dikin, guncaw e.

${ ./bench.md }

## Taybetmendî

- Nirxên rêberiyê yên bi firehiya sabît û stratejiya dabeşkirina baldar a 60/30 bi kar tîne; kovikên mezin pêşî tên bicihkirin û bi derxistina kûkûyê ya sînordarkirî re têkildar in.
- Cihên zêdebûnê bi [eliasfano](https://crates.io/crates/eliasfano) wekî rêzek monoton a ne-kêmtir tên kodkirin û piştgirî didin lêpirsînên deynkirî yên bê-koşandin.
- Di dema avakirinê de heshkirinên dubare vedikole û têketinê red dike, da ku pevçûnên bêdeng pêşî bên standin.
- Formata serialîzasyonê hejmareke sêhrî û piştrastkirina guhertoyê dihewîne; di qonaxa vekodandinê de qada serî, sînorên dirêjahiyê û qada nirxên ji nû ve nexşandinê bi tundî tên kontrolkirin.
- `PtrMphRef` peyda dike ku byteyên serialîzekirî rasterast deyn bike, bêyî veqetandina bîranînê ya zêde û daxwazên hevrêzkirinê.
- Pêkanîna Rustê ya bi tevahî ewle ye, bêyî tu `unsafe`.

## Nîşandana bikaranînê

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Ji berheva mifteyên strîngên statîk tabloyeke heshkirinê ya herî baş ava bike.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Piştrast bike ku her mifte bi awayekî yekta li cihê di navbera 0..len de tê nexşandin.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Bi SIMD indeksên lêpirsînê bi awayê komî tevlihev bike.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Ji byteyên serialîzekirî rasterast dîtineke bê-koşandin ava bike.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Şîroveya navgînê

- `PtrMph`: Tabloyeke heshkirinê ya herî baş e ku xwediyê depokirina bingehîn e û `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` û `as_ref` peyda dike.
- `PtrMphRef`: Dîtineke tenê-xwendinê ya bê-koşandin e ku li ser byteyên serialîzekirî an `PtrMph` ava dibe û `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` û `is_empty` peyda dike.
- `Error`: Enumeke xeletiyê ye ku di dema têkçûna avakirinê û vekodandinê de tê vegerandin û `Display` û `core::error::Error` pêk tîne.
