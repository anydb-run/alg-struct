# Bájtos prefixindex

`PrefixIndex` olvasásközpontú, kevés írást igénylő útválasztási és előfizetési táblákhoz nem módosítható pillanatképeket épít. A szomszédos ágakat folyamatos csomópontintervallumokba csoportosítja, a közös útvonalból pedig csak egy példányt tárol. A lekérdezés egyetlen útvonal mentén történő illesztéssel működik, nem foglal memóriát, és nem függ a karakterkódolástól.

## Használat

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` a rövidebbtől a hosszabbig haladva adja vissza a prefix bájtjainak számát és az értékekre mutató hivatkozásokat. Az útválasztás először kiszűri a hatálytalan bejegyzéseket, majd az utolsó elemet veszi. Az előfizetés minden illeszkedőt megtart. Az üres prefix bármely kulccsal illeszkedik, ismétlődő prefix esetén az utolsó érték érvényesül, az azonos prefixhez tartozó több előfizetőt pedig előbb csoportosítani kell.

Az összeállítás során először bájt szerint stabilan rendezik az elemeket, majd közös prefixek szerint csoportosítják. Lekérdezéskor az egyetlen ágú vagy az összes első bájtot lefedő csomópontoknál közvetlenül meghatározható a hely; a többi csomópontnál bináris keresést alkalmaznak, majd az entire címkét összehasonlítják. Az ágak száma az egy bájt értéktartományával korlátozott, a futásidő pedig lineárisan nő a lekérdezési kulcs hosszával. A frissítéshez újra fel kell építeni a pillanatképet; a váltás idején egyszerre kell memóriát biztosítani az új és a régi indexhez, valamint az összeállítási pufferhez is.
