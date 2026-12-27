# flat_ht

Litteän hash-taulukon kirjasto vektoripohjaisella tarkistuksella, joka on tarkoitettu tietokantojen hash-yhdistelyn, hash-aggregoinnin ja deduplikaation laskentoihin. Toteutus on täysin turvallisesti Rustilla ja tukee `no_std`-ympäristöä. [fearless_simd](https://crates.io/crates/fearless_simd) -kirjaston avulla 16 ohjausbaittia voidaan verrata rinnakkain yhdellä kertaa, ja 7-bittinen sormenjälki yhdessä 87,5 % enimmäiskuormitustekijän kanssa parantavat välimuistiosumatiheyttä.

## Ominaisuudet

- 16-kanavainen vektoriohjausryhmä: `match_byte` suodattaa ohjausbaiteja rinnakkain, minkä ansiosta useimmat pätevättömät tarkistukset voidaan karistaa yhdellä välimuistirivin lukuoperaatiolla
- `FlatMultiMap`: Sisäänrakennettu upotettu riviketju, joka tilastaa kuormituksen hash-kanavien mukaan. Toistuvien avainten vinoutuminen ei käynnistä turhaa laajentamista, ja 32-bittisen indeksirajan ylittäminen palauttaa eksplisiittisen virheen
- `FlatGroupTable`: Varaa hash-aggregointia ja deduplikaatiota varten jatkuvia tiheitä ryhmätunnuksia, jolloin avaintiedot voidaan jättää kopioimatta ulkoiseen sarakemuotoiseen muistiin tai muistipoolin puskuriin
- Nollaa `unsafe`-kohtaa; tukee `no_std`-ympäristöä yhdessä `alloc`-ominaisuuden kanssa

## Käyttöesimerkki

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Hash-yhdistelyn rakentajapuolen moniarvomainen mapping, joka tukee toistuvia avaimia ja tyhjiä rivejä.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Hash-aggregointia ja deduplikaatiota varten jatkuvia ryhmätunnuksia tukeva taulukko.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Rajapintojen kuvaus

- `FlatMultiMap` ja `ChainIter`: Moniarvoinen riviketjuun perustuva hash-taulukko ja ketjullinen iteraattori, jotka tarjoavat `push_many`, `lookup`, `probe`, `probe_batch`, `clear` ja `release`
- `FlatGroupTable`: Tiheiden ryhmätunnusten hash-taulukko, joka tarjoaa `find`, `find_or_insert` ja `clear`
- `match_byte`: 16-bittisen ohjausryhmän vektoritason vertailufunktio
- `Error`: Indeksirajan ylittymistä kuvaava enum-tyyppi
