# Bytevoorvoegselindex

`PrefixIndex` bouwt een onveranderlijk snapshot voor de lees- en schrijftafels (routing- en abonnementstabel) die voornamelijk worden gelezen en zelden worden geschreven. Het plaatst aangrenzende takken in aaneengesloten node-intervallen en bewaart een gemeenschappelijk pad slechts één keer. Een zoekopdracht volgt één pad, zonder geheugen toe te wijzen en zonder afhankelijk te zijn van de tekencodering.

## Gebruik

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` retourneert, van kort naar lang, het aantal bytes van de voorvoegsels en een referentie naar de waarde. Bij routing worden eerst ongeldige vermeldingen gefilterd en vervolgens het laatste item genomen. Bij abonnementen blijven alle overeenkomsten behouden. Een leeg voorvoegsel komt overeen met elke sleutel; bij herhaalde voorvoegsels wordt de laatste waarde genomen, en meerdere abonnees met hetzelfde voorvoegsel moeten eerst worden gegroepeerd.

Bij het opbouwen wordt eerst stabiel gesorteerd op bytes, waarna wordt gegroepeerd op gemeenschappelijke voorvoegsels. Tijdens een zoekopdracht wordt direct gelokaliseerd bij nodes met één tak of nodes die alle beginbytes dekken; voor overige nodes wordt binaire zoekopdracht gebruikt, gevolgd door een vergelijking van het volledige label. Het aantal takken wordt beperkt door het waardenbereik van één byte, en de uitvoeringstijd neemt lineair toe met de lengte van de te zoeken sleutel. Updates vereisen dat het snapshot opnieuw wordt opgebouwd; tijdens de overschakeling moet tegelijkertijd geheugen worden gereserveerd voor de oude en nieuwe indexen en voor de buildbuffer.
