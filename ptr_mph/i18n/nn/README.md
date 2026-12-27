# ptr_mph

PtrHash-bibliotek for minimalt perfekt hashing av statiske mengder av unike nøklar, med støtte for `no_std` og utlånsvist utan kopiering; brukar [eliasfano](https://crates.io/crates/eliasfano) til kompresjon av overflytt-nymapping, [ihash](https://crates.io/crates/ihash) for byte-nøkkelhasj, og [fearless_simd](https://crates.io/crates/fearless_simd) for å akselerere samla hasjmikse og pilotverdirekning.

Eigna for scenario med låg minnesteikn og konstant tid for lokalisering, til dømes leksikainndeks, statiske rutetabellar og berre-lesbare nøkkel-verdi-snapshotar.

${ ./bench.md }

## Trekk

- Brukar fastbreidde pilotverdiar og ein 60/30-skau bucket-strategi, der store bucketar vert plasserte fyrst og kombinerast med avgrensa cuckoo-eviksjon
- Overflytsspor vert kodde som monotone ikkje-avtakande sekvensar via [eliasfano](https://crates.io/crates/eliasfano), med støtte for utlånsvist utan kopiering
- Detekterar dobbelte hasjar ved bygging og avviser inndata, for å unngå stille kollisjonar
- Serialiseringsformatet inneheld magisk tal og versjonssjekk; ved dekoding vert headerfelt, lengdebegrensingar og nymappingsverdimråde strengt validerte
- Gir `PtrMphRef` som direkte lånar serialiserte bytes, utan ekstra minneallokering eller justeringskrav
- Rent trygg implementasjon i Rust, null `unsafe`

## Bruksdemonstrasjon

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Byggjer ein minimal perfekt hasjetabell basert på ein statisk mengd med stregnøklar.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifiserer at kvar nøkkel er entydig kartlagt til eit spor i 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Brukar SIMD-samla mikse for spor-oppslag.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Byggjer ein utlånsvist utan kopiering direkte frå serialiserte bytes.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Interfareskildring

- `PtrMph`: Minimalt perfekt hasjetabell som eiger det underliggjande lagret, gir `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: Utlånsvist utan kopiering berre for lesing, basert på serialiserte bytes eller `PtrMph`, gir `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: Feilenummer som vert returnert ved mislukka bygging og dekoding, implementerer `Display` og `core::error::Error`
