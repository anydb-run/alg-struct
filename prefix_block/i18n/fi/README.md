# prefix_block

Deterministinen uudelleenkäynnistyspisteiden prefiksi-incrementaalisesti järjestettyjen lohkojen koodaus- ja purkukirjasto. Tukee `no_std`-ympäristöä ja nollakopiointiin perustuvia lainattuja näkymiä.

Käyttää [eliasfano](https://crates.io/crates/eliasfano) -kirjastoa uudelleenkäynnistyspisteiden tavuseiät kompaktisti indeksoimaan ja [fearless_simd](https://crates.io/crates/fearless_simd) -kirjastoa vierekkäisten avainten yhteisen prefiksin pituuden vektoroidussa laskussa. Soveltuu SST-datalohkoihin ja komakteihin objektien metatietolohkoihin.

${ ./bench.md }

## Ominaisuudet

- Kirjoitettavien avainten on ehdottomasti kasvava tavujärjestyksessä; toistuvia tai järjestyksestä poikkeavia avaimia hylätään
- Tallentaa uudelleenkäynnistysvälein koko avaimen sekä prefiksi-incrementaalisen liitteen ja yhdistää ne muuttuvan pituuden kokonaislukupakkausmenetelmään toistuvien prefiksien kulujen vähentämiseksi
- Koodaa uudelleenkäynnistyspisteiden tavuseiät Elias-Fano-koodauksella, ja purkupuoli paikantaa ne binäärihaulla nollakopiointiin perustuvien näkymien kautta
- Lohtu sisältää tunnusluvun, version, varatut liput ja pituustarkistuksen; katkaistuille, vaurioituneille tai virheellisesti muotoilluille syötteille palautetaan virhe ilman kaatumista
- `get` suorittaa hakan ilman varausalusto-allokaatiota ja palauttaa lainatun arvon viipaleen; kaksisuuntainen kursori tukee eteen- ja taaksepäin tapahtuvaa läpikäyntiä
- Puhtaasti turvallinen Rust-toteutus, ei yhtään `unsafe`-osuuksia

## Käyttöesimerkki

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Kirjoita usean tenantin objektin avaimet, jotka kasvavat ehdottomasti tavujärjestyksessä.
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

  // Tarkista nollakopiointiin perustuen ja suorita pistehaku.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Etsi ensimmäinen tavoitetta suurempi tai siihen yhtä suuri avain ja käy läpi eteenpäin.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Rajapinnan kuvaus

- `DEFAULT_RESTART_INTERVAL`: oletusarvoinen uudelleenkäynnistyspisteiden välinen vakio
- `BlockBuilder`: lohkonrakennin, jossa metodit `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` ja `finish_into`
- `BlockRef`: serialisoitujen tavujen perustalle rakentuva nollakopiointiin perustuva vain-lukuinen näkymä, jossa metodit `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` ja `iter`
- `Cursor`: kaksisuuntainen kursori, jossa metodit `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` ja `seek_to_last`
- `common_prefix_len`: laskee kahden tavuviipaleen pisimmän yhteisen prefiksin pituuden vektorioituja ohjeita käyttäen
- `Error`: rakentamisen tai tarkistuksen epäonnistuessa palautettava virheenumeraatio, joka toteuttaa `Display`- ja `core::error::Error`-rajapinnat
