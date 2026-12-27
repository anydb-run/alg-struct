# Byteprefixindexering

`PrefixIndex` skapar oföränderliga ögonblicksbilder för routningstabeller och prenumerationstabeller som dominerats av läsningar. Den placerar närbelägna grenar i sammanhängande nodintervall och sparar gemensamma vägar endast en gång. Sökningar matchar längs en enda väg, allokerar inget minne och är oberoende av teckenkodning.

## Användning

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` returnerar prefixens byteantal och referenser till värdena, sorterade från kortaste till längst. Vid routning filtreras ogiltiga poster bort först, varefter den sista matchande posten hämtas. Vid prenumeration behålls alla matchningar. Ett tomt prefix matchar valfri nyckel, vid upprepade prefix används det sista värdet, och flera prenumeranter med samma prefix måste grupperas först.

Vid konstruktion sorteras posterna stabilt bytevis och grupperas därefter efter gemensam prefix. Vid sökning lokaliserar man positionen direkt om noden har en enda gren eller täcker alla möjliga första bytes, medan övriga noder hanteras med binärsökning följt av jämförelse av hela etiketten. Antalet grenar begränsas av ett enskilt bytes värdemängd, och söktiden ökar linjärt med nyckelns längd. Uppdateringar kräver att ögonblicksbilden byggs om, och under omkopplingen måste minne reserveras för både det nya och det gamla indexet samt för konstruktionens buffert.
