# ptr_mph

Staattisille uniikeille avainjoukoille tarkoitettu PtrHash-miinin täydellisen hashauksen kirjasto, joka tukee `no_std`-ympäristöä ja nollakopiointiin perustuvia lainattuja näkymiä, käyttää [eliasfano](https://crates.io/crates/eliasfano) -pakkausta ylivuotolokkien uudelleenmappauksen tiivistämiseen, tuottaa tavuavainhashauksen [ihash](https://crates.io/crates/ihash) -kirjaston kautta sekä hyödyntää [fearless_simd](https://crates.io/crates/fearless_simd) -kirjastoa massahashauksen sekoittamisen ja ohjausarvojen laskennan kiihdyttämiseen.

Soveltuu mm. sanakirja-indeksointiin, staattisiin reititustaulukoihin ja vain-lukuaviin avain–arvo-tilannekuihin, joissa painotetaan pientä muistijalanjälkeä ja vakioaikaista hakua.

${ ./bench.md }

## Ominaisuudet

- Käyttää kiinteäleveyteisiä ohjausarvoja ja 60/30-vinoutunutta lokitusstrategiaa, jossa suuret lokit asetetaan etusijalle ja niitä täydennetään rajoitetulla kyyhkynenpoistolla
- Ylivuotolokat koodataan [eliasfano](https://crates.io/crates/eliasfano) -koodilla monotonisesti epäeneväksi jonoksi, mikä tukee nollakopiointiin perustuvia lainattuja kyselyitä
- Havaitsee rakennusvaiheessa päällekkäiset hashaukset ja hylkää syötteet, estäen hiljaiset ristiriidat
- Sarjakuvausmuoto sisältää tunnusmerkin ja versotarkistuksen, ja dekoodausvaiheessa päätietokentät, pituusrajoitukset sekä uudelleenmappausarvojen määritelmäalue tarkistetaan tiukasti
- Tarjoaa `PtrMphRef`-tyypin, jolla sarjakuvasarjan bittit lainataan suoraan ilman lisämuistinvapautuksia tai kohdistusvaatimuksia
- Puhtaasti turvallinen Rust-toteutus, jossa ei ole `unsafe`-kohtia

## Käyttöesimerkki

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Rakenna minimaalinen täydellinen hashataulukko staattisten merkkijonoavainjoukon pohjalta.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Varmista, että jokainen avain mappautuu yksilöllisesti lokille välillä 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Käytä SIMD-massasekoitusta kyselyindeksien hakuun.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Luo nollakopiointinäky suoraan sarjakuvasarjan bittien pohjalta.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Käyttöliittymä

- `PtrMph` – minimaalinen täydellinen hashataulukko, joka hallitsee alati tallennusalueen, ja tarjoaa metodit `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` ja `as_ref`
- `PtrMphRef` – sarjakuvasarjan bittien tai `PtrMph`-objeksin pohjalta toimiva nollakopiointiin perustuva vain-lukuun näky, joka tarjoaa metodit `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` ja `is_empty`
- `Error` – rakennus- tai dekoodausvirheessä palautettava virheenum, joka toteuttaa `Display`- ja `core::error::Error`-rajapinnat
