# prefix_block

Knjižnica za kodiranje in dekodiranje urejenih blokov s predponami in inkrementi determinističnih točk ponovnega zagona, ki podpira `no_std` ter posojene poglede brez kopiranja.

Uporablja [eliasfano](https://crates.io/crates/eliasfano) za kompaktno indeksiranje bajtnih premikov točk ponovnega zagona ter [fearless_simd](https://crates.io/crates/fearless_simd) za vektorizirano izračunavanje skupne dolžine predpon sosednjih ključev; primerno za podatkovne bloke SST in kompaktne bloke metapodatkov objektov.

${ ./bench.md }

## Značilnosti

- Nujno zahteva, da se ključi zapisujejo v naraščajočem bajtnem zaporedju; podvojene ali neurejene ključe zavrne
- Na podlagi intervala ponovnega zagona shranjuje celotne ključe in inkrementalne sufikse predpon; v kombinaciji s kodiranjem poljubno dolgih celih števil zmanjša strošek ponavljajočih se predpon
- Za bajtne premike točk ponovnega zagona uporablja kodiranje Elias–Fano; dekodirna stran s pogledom brez kopiranja določa položaj z binarnim iskanjem
- Repa vsebuje magično številko, različico, rezervirane zastavice in preverjanje dolžine; pri skrajšanem, poškodovanem ali neveljavnem razporedu vrne napako namesto da bi povzročilo sesuvanje
- `get` poišče brez alokacije na kupu in vrne rez posojene vrednosti; dvosmerni kazalec omogoča zaporedno in obrnjeno prehajanje
- Povsem varna implementacija v Rustu, brez `unsafe`.

## Primer uporabe

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Zapisovanje večnajemniških ključev objektov, strogo naraščajočih po bajtnem zaporedju.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Preverjanje brez kopiranja in izvedba točnega poizkisa.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Določitev prvega ključa, ki je večji ali enak cilju, in prehajanje naprej.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Opis vmesnika

- `DEFAULT_RESTART_INTERVAL`: privzeta konstanta intervala med točkami ponovnega zagona
- `BlockBuilder`: graditelj bloka; zagotavlja `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` in `finish_into`
- `BlockRef`: berljiv pogled brez kopiranja na podlagi serializiranih bajt; zagotavlja `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` in `iter`
- `Cursor`: dvosmerni kazalec; zagotavlja `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` in `seek_to_last`
- `common_prefix_len`: z vektorskimi navodili izračuna največjo dolžino skupne predpon dveh bajtnih rezov
- `Error`: nalog za napake, ki se vrnejo ob neuspehu gradnje ali preverjanja; implementira `Display` in `core::error::Error`
