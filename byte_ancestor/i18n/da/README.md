# Bytepræfixindeks

`PrefixIndex` bygger immutable snapshots til routing- og abonnementstabeller med høj læse- og lav skrivebelastning. Tilstødende grene placeres i sammenhængende nodeintervaller, og fælles stier opbevares kun én gang. Spørgsmål matcher langs én sti, allokerer ingen hukommelse og er uafhængige af karakterkodning.

## Brug

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` returnerer byteantal og værdireferencer for præfikser i rækkefølgen kort til lang. Routing filtrerer først deaktiverede posteringer og tager derefter den sidste. Abonnementer beholder alle matches. En tom præfix matcher vilkårlige nøgler, ved duplikerede præfikser tages den sidste værdi, og flere abonnenter med samme præfix skal grupperes først.

Ved opbygning sorteres stabilt efter byte, hvorefter der grupperes efter fælles præfix. Når et spørgsmål møder en node med kun én gren eller der dækker alle mulige første byte, placeres resultatet direkte. Øvrige noder søges med binær søgning, hvorefter hele etiketsektioner sammenlignes. Antallet af grene er begrænset af værdiområdet for ét byte, og køretiden vokser lineært med længden af den forespurgte nøgle. Opdateringer kræver genopbygning af snapshot, og under skift skal der reserveres hukommelse simultant til både det gamle og det nye indeks samt byggeribufferen.
