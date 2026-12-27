# ptr_mph

PtrHash — minimālās perfektās hašešanas bibliotēka statiskām unikālo atslēgu kopām; atbalsta `no_std` un bezkopēšanas aizņēmuma skatījumus, izmanto [eliasfano](https://crates.io/crates/eliasfano) pārplūšanas pārkārtošanas saspiešanai, nodrošina baitu atslēgu hašešanu ar [ihash](https://crates.io/crates/ihash) un paātrina masveida hašešanas apvienošanu un vadības vērtību aprēķinus ar [fearless_simd](https://crates.io/crates/fearless_simd).

Piemērota vārdnīcu indeksēšanai, statiskām maršrutēšanas tabulām, tikai lasāmiem atslēgu–vērtību momentuzņēmumiem un citiem scenārijiem, kuros svarīgs ir neliels atmiņas patēriņš un konstanta laika atrašana.

${ ./bench.md }

## Funkcionalitātes

- Izmanto fiksēta platumu vadības vērtības un 60/30 slīpuma sadalījuma stratēģiju; lielākie kausi tiek izvietoti pirmie, un to papildina ierobežots kukuļu izspiešanas mehānisms
- Pārplūšanas slotes tiek kodētas ar [eliasfano](https://crates.io/crates/eliasfano) kā monotona nesarūkoša virkne, atbalstot bezkopēšanas aizņēmuma vaicājumus
- Izveides laikā tiek konstatētas atkārtotas hašešanas un ievads tiek noraidīts, novēršot klusus konfliktus
- Serializācijas formāts ietver maģisko skaitli un versijas validāciju; dekodēšanas laikā tiek stingri pārbaudīti galvenes lauki, garuma robežas un pārkārtošanas vērtību diapazons
- Nodrošina `PtrMphRef`, kas ļauj tieši aizņemties serializētos baitus bez papildu atmiņas piesaistes un izlīdzināšanas prasībām
- Tīra, droša Rust implementācija, bez `unsafe`

## Lietošanas demonstrācija

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Izveido minimālo perfektās hašešanas tabulu, pamatojoties uz statisku virkņu atslēgu kopu.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Pārbauda, ka katra atslēga tiek unikāli piešķirta slotei diapazonā 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Izmanto SIMD, lai masveidā apvienotu vaicājumu indeksus.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Izveido bezkopēšanas skatījumu tieši no serializētajiem baitiem.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Saskarnes apraksts

- `PtrMph`: minimālās perfektās hašešanas tabula, kurai pieder pamatā esošais krājums; nodrošina `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: bezkopēšanas tikai lasāms skatījums, kas balstīts uz serializētajiem baitiem vai `PtrMph`; nodrošina `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: kļūdu uzskaitījums, kas tiek atgriezts izveides vai dekodēšanas kļūdu gadījumā; īsteno `Display` un `core::error::Error`
