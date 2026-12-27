# Indicele prefixelor de octeți

`PrefixIndex` construiește o instantanee imuabilă pentru tabelele de rutare și de abonare, optimizate pentru citiri multiple și scrieri rare. Ramurile adiacente sunt plasate în intervale continue de noduri, iar căile comune se stochează o singură dată. Interogările se potrivesc de-a lungul unei singure căi, fără alocare de memorie și fără dependență de codificarea caracterelor.

## Utilizare

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` returnează, de la cel mai scurt la cel mai lung, numărul de octeți ai prefixului și o referință la valoare. Rutarea filtrează mai întâi intrările expirate, apoi preia ultima. Abonarea păstrează toate potrivirile. Un prefix gol se potrivește cu orice cheie; pentru prefixe duplicate, se preia ultima valoare, iar abonații cu același prefix trebuie grupați anterior.

La construire, se realizează o sortare stabilă pe octeți, urmată de gruparea pe prefixe comune. La interogare, nodurile cu o singură ramură sau care acoperă toți octeții primari sunt localizate direct; pentru celelalte noduri se folosește căutarea binară, urmată de compararea întregii etichete. Numărul de ramuri este limitat de intervalul de valori al unui singur octet, iar timpul de execuție crește liniar odată cu lungimea cheii de interogare. Actualizările necesită reconstruirea instantaneei; în timpul comutării, trebuie rezervată memorie simultan pentru indicii vechi și noi, precum și pentru bufferul de construire.
