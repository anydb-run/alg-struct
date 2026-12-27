# loser_tree

Eine Bibliothek für flache Array-Loser-Trees, gerichtet auf Merge-Compression in Storage-Engines und externes Sortieren von Datenbanken. Implementiert in rein sicherem Rust, unterstützt `no_std`, keine externen Abhängigkeiten.

Im Vergleich zum klassischen Binär-Heap, der bei jeder Entnahme bis zu das Doppelte der Logarithmus-Anzahl an Vergleichen erfordert, reduziert der Loser-Tree die Vergleichsschritte pro Durchgang auf `ceil(log2(k))`. Bei Schlüsselgleichheit entscheidet er stabil anhand der aufsteigenden Stream-Nummer, was ideal zu LSM-Schichtpriorisierung und stabilem SQL-Merge passt.

## Merkmale

- Flaches, zusammenhängendes Array-Layout: Es wird lediglich ein Loser-Index-Array mit Zweierpotenz-Größe gepflegt, was eine ausgezeichnete Cache-Lokalität gewährleistet
- Stabile Entscheidungssemantik: Bei gleichen Schlüsseln wird stets der Eingabestream mit der kleineren Nummer zuerst ausgegeben
- Ersatz ohne zusätzliche Kopien: `replace_winner` führt Entnahme und Nachrücken in einem einzigen Durchlauf durch
- Keine `unsafe`-Blöcke, keine Abhängigkeiten; unterstützt `no_std` in Kombination mit `alloc`

## Anwendungsbeispiel

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## Schnittstellenbeschreibung

- `LoserTree::with_ord`: Erzeugt einen Min-Loser-Tree basierend auf `Ord`
- `LoserTree::new`: Erzeugt einen Loser-Tree anhand einer benutzerdefinierten Vergleichsfunktion
- `peek_winner`, `replace_winner`, `pop_winner`: Zeigen den aktuellen Gewinner an, ersetzen ihn bzw. entfernen ihn
- `stream_len`, `is_empty`: Ermitteln die Anzahl der Eingabestreams bzw. den Erschöpfungszustand
