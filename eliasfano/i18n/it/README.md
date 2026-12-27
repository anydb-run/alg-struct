# eliasfano

Libreria compatta di codifica/decodifica Elias-Fano per sequenze monotone non decrescenti di `u64`; supporta `no_std` e viste di prestito zero-copy, e accelera tramite [fearless_simd](https://crates.io/crates/fearless_simd) la suddivisione e il ripristino in blocco dei bit di ordine superiore e inferiore.

Adatta a scenari di sequenze ordinate di interi sensibili allo spazio, come indici di offset dei blocchi SST e liste invertite.

${ ./bench.md }

## Caratteristiche

- Archiviazione combinata di un array compatto a bit per i valori di ordine inferiore e di una bitmap a codifica unaria per i valori di ordine superiore, con spazio prossimo al limite inferiore dell'informazione.
- Indice `select1` con campionamento periodico, che consente letture casuali in tempo costante e ricerche rapide del successore.
- Formato di serializzazione con magic number e verifica della versione; la fase di decodifica valida rigorosamente lunghezza, bit di padding, indici di campionamento, limiti di overflow e monotonia.
- Fornisce `EliasFanoRef` per il prestito diretto dei byte serializzati, senza allocazioni di memoria aggiuntive né requisiti di allineamento.
- Implementazione interamente sicura in Rust, con zero `unsafe`.

## Esempio d'uso

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Costruire una sequenza monotona non decrescente di offset, ad esempio le posizioni dei blocchi SST o una lista invertita.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Lettura casuale e ricerca del successore.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Lettura casuale in blocco.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Costruire direttamente una vista zero-copy a partire dai byte serializzati.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Descrizione delle interfacce

- `EliasFano`: struttura di codifica/decodifica che detiene l'archiviazione sottostante; fornisce `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`.
- `EliasFanoRef`: vista di sola lettura zero-copy basata su byte serializzati o su un `EliasFano`; fornisce `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`.
- `Iter`: iteratore che percorre in ordine tutti i valori; implementa `Iterator` e `ExactSizeIterator`.
- `Error`: enum di errore restituita in caso di fallimento della codifica o della validazione; implementa `Display` e `core::error::Error`.
