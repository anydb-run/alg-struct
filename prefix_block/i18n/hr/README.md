# prefix_block

Knjižnica za kodiranje i dekodiranje determinističkih uređenih blokih s točkama ponovnog pokretanja i porastom prefiksa, uz podršku za `no_std` i posuđene prikaze bez kopiranja.

Koristi [eliasfano](https://crates.io/crates/eliasfano) za kompaktno indeksiranje bajtovih pomaka točaka ponovnog pokretanja i [fearless_simd](https://crates.io/crates/fearless_simd) za vektorsko izračunavanje duljine zajedničkog prefiksa susjednih ključeva; prikladno za SST blokove podataka i kompaktne blokove metapodataka objekata.

${ ./bench.md }

## Značajke

- Strogo zahtijeva da se ključevi zapisuju u rastućem bajtovom redoslijedu; duplikati i neuređeni ključevi odbijaju se.
- Pohranjuje cijele ključeve i sufikse s porastom prefiksa prema intervalu ponovnog pokretanja, uz varijabilno kodiranje cijelih brojeva radi smanjenja troška ponavljanih prefiksa.
- Elias-Fano kodiranjem bajtovih pomaka točaka ponovnog pokretanja, dekodiranje binarnom pretragom putem prikaza bez kopiranja.
- Rep sadrži magični broj, verziju, rezervirane zastavice i provjedu duljine; za prekid, oštećenje ili nevaljani raspored ulaza vraća se pogreška, a ne dođe do pada.
- `get` izvodi pretragu bez dodjele na hrpi i vraća posuđeni presjek vrijednosti; dvosmjerni kursor podržava redoslijedno i obrnuto prolazak.
- Isključivo sigurna Rust implementacija, bez `unsafe`.

## Primjer uporabe

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Zapisivanje ključeva višestambenih objekata koji se strogo povećavaju po bajtovom redoslijedu.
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

  // Provjera bez kopiranja i izvođenje pretrage po točki.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Pomicanje na prvi ključ veći ili jednak ciljnom te prolazak nadalje.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Opis sučelja

- `DEFAULT_RESTART_INTERVAL`: konstanta za zadani razmak između točaka ponovnog pokretanja.
- `BlockBuilder`: konstruktor blokova, pruža `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` i `finish_into`.
- `BlockRef`: samočitljivi prikaz bez kopiranja na temelju serializiranih bajtova, pruža `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` i `iter`.
- `Cursor`: dvosmjerni kursor, pruža `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` i `seek_to_last`.
- `common_prefix_len`: na temelju vektorskih instrukcija izračunava duljinu najdužeg zajedničkog prefiksa dvaju presjeka bajtova.
- `Error`: enumeracija pogrešaka koja se vraća pri neuspjelu izgradnje ili provjere, implementira `Display` i `core::error::Error`.
