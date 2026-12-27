# Indeks bajtovskih prefiksa

`PrefixIndex` izrađuje nepromjenjive snimke tablica usmjeravanja i pretplata, koje se uglavnom čitaju, a rijetko ažuriraju. Susjedne grane smješta u susjedne raspone čvorova, a zajedničke putove pohranjuje samo jednom. Pretraga prati jedan put, ne dodjeljuje memoriju i ne ovisi o kodiranju znakova.

## Upotreba

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` vraća broj bajtova prefiksa i referencu na vrijednost, od najkraćeg prema najdužem. Tablica usmjeravanja najprije filtrira nevažeće stavke, a zatim uzima posljednju. Pretplate zadržavaju sva podudaranja. Prazan prefiks podudara se s bilo kojim ključem, a kod ponovljenih prefiksa uzima se posljednja vrijednost; pretplatnike s istim prefiksom potrebno je najprije grupirati.

Prilikom izrade podaci se stabilno sortiraju po bajtovima, a zatim grupiraju prema zajedničkim prefiksima. Tijekom pretrage čvor s jednom granom ili čvor koji obuhvaća sve početne bajtove izravno se pronalazi; za ostale čvorove primjenjuje se binarna pretraga, nakon čega se uspoređuje cijela oznaka. Broj grana ograničen je rasponom vrijednosti jednog bajta, a vrijeme izvođenja linearno raste s duljinom ključa pretrage. Ažuriranje zahtijeva ponovnu izradu snimke, pa se tijekom prebacivanja memorija mora rezervirati istodobno za stari i novi indeks te za međuspremnik za izradu.
