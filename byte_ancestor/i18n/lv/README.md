# Bītu prefiksa indekss

`matching` atgriež prefiksa bītu skaitu un vērtības norādes no īsākā uz garāko. Maršrutēšana vispirms izfiltrē neaktuālos ierakstus, pēc tam ņem pēdējo pozīciju. Abonēšana saglabā visus sakritības. Tukšais prefikss sakrīt ar jebkuru atslēgu; atkārtojoties prefiksam tiek ņemta pēdējā vērtība; vairāki abonenti ar vienu un to pašu prefiksu vispirms jāapkopojos grupās.

## Lietošana

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` atgriež prefiksa bītu skaitu un norādes uz vērtībām no īsākā uz garāko. Maršrutēšana vispirms izfiltrē neaktuālos ierakstus, pēc tam ņem pēdējo vienumu. Abonēšana saglabā visas sakritības. Tukšais prefikss sakrīt ar jebkuru atslēgu; atkārtojoties prefiksam tiek ņemta pēdējā vērtība; vairākiem abonentiem ar vienu un to pašu prefiksu vispirms jāveic grupēšana.

Veidošanas laikā tiek veikta stabila kārtošana pēc bītiem, pēc tam grupēšana pēc kopīga prefiksa. Vaicājums, sastopot vienzaru mezglu vai mezglu, kas aptver visas iespējamās pirmo bītu vērtības, tieši to nosaka; pārējos mezglos tiek izmantota binārā meklēšana, pēc tam salīdzināta visa etiķete. Zaru skaits ir ierobežots ar viena bīta vērtību diapazonu, un izpildes laiks lineāri pieaug atbilstoši meklējamās atslēgas garumam. Atjauninājums prasa mirkļa stāvokļa pārekonstruēšanu; pārslēgšanas laikā atmiņa vienlaikus jārezervē gan vecajam, gan jaunajam indeksam, gan veidošanas buferim.
