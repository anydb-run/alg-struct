# Byte-Präfix-Index

`PrefixIndex` baut unveränderliche Snapshots für Routing- und Abonnementtabellen mit hohem Lese- und geringem Schreibanteil. Benachbarte Zweige werden in zusammenhängenden Knotenbereichen angelegt; gemeinsame Pfade werden nur einmal gespeichert. Abfragen erfolgen entlang eines einzelnen Pfades, ohne Speicherzuweisung und unabhängig von der Zeichencodierung.

## Verwendung

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` liefert die Byteanzahl der Präfixe und Verweise auf die Werte in aufsteigender Reihenfolge der Präfixlänge. Beim Routing werden zunächst ungültige Einträge herausgefiltert, dann wird der letzte Eintrag entnommen. Abonnementabfragen behalten alle Treffer bei. Ein leeres Präfix passt zu jedem Schlüssel; bei sich wiederholenden Präfixen gilt der jeweils letzte Wert. Mehrere Abonnenten mit demselben Präfix müssen vorab gruppiert werden.

Beim Aufbau wird eine stabile Bytesortierung durchgeführt, anschließend erfolgt eine Gruppierung nach gemeinsamen Präfixen. Treffen Abfragen auf einen Einzelzweig oder einen Knoten, der alle Anfangsbytes abdeckt, wird direkt positioniert; ansonsten wird eine binäre Suche angewandt, gefolgt vom Vergleich des gesamten Kennzeichnungstextes. Die Zweiganzahl ist durch den Wertebereich eines einzelnen Bytes begrenzt; die Laufzeit wächst linear mit der Länge des Abfrageschlüssels. Aktualisierungen erfordern den Neuaufbau des Snapshots. Während des Wechsels ist Speicher für alten und neuen Index sowie für den Aufbaupuffer zugleich vorzubestellen.
