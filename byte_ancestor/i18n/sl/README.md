# Predponni indeks po bajtih

`PrefixIndex` zgradi nespremenljive posnetke za tabele usmerjanja in naročil, kjer so branja pogostejša od zapisovanj. Sosednje veje postavi v zvezne razpoke vozlišč, skupne poti pa shrani le enkrat. Ujemanje poizvedbe se izvede po eni sami poti, brez dodelitve spomnika in neodvisno od znakovnega kodiranja.

## Uporaba

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` vrne število bajtov predpone in referenco na vrednost, od krajših proti daljšim. Usmerjanje najprej filtrira neveljavne vnose, nato pa vzame zadnjo postavko. Naročila ohranijo vsa ujemanja. Prazna predpona se ujame s poljubnim ključem, ponovljene predpone vzamejo zadnjo vrednost, več naročnikov z isto predpono pa je treba najprej združiti v skupine.

Med gradnjo se najprej stabilno razvrsti po bajtih, nato pa po skupnih predponah združi v skupine. Poizvedba, ki naleti na vozlišče z eno samo vejo ali na vozlišče, ki pokriva vse možne začetne baje, se takoj usmeri; za ostala vozlišča se uporabi binarno iskanje, nato pa se primerja celotna oznaka. Število vej je omejeno z obsegom vrednosti enojnega bajta, čas izvajanja pa linearno narašča s dolžino iskalnega ključa. Posodobitev zahteva ponovno gradnjo posnetka, med preklapljanjem pa je treba hkrati pridržati spomnik za star in nov indeks ter medpomnilnik za gradnjo.
