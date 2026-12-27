# prefix_block

Libreria di codifica e decodifica di blocchi ordinati con incrementi di prefisso e punti di riavvio deterministici, con supporto per `no_std` e viste a prestito senza copia.

Utilizza [eliasfano](https://crates.io/crates/eliasfano) per indicizzare in modo compatto gli offset in byte dei punti di riavvio e [fearless_simd](https://crates.io/crates/fearless_simd) per calcolare in vettore la lunghezza del prefisso condiviso tra chiavi adiacenti; adatto per blocchi di dati SST e blocchi compatti di metadati degli oggetti.

${ ./bench.md }

## Caratteristiche

- Richiede rigorosamente che le chiavi scritte siano in ordine crescente di byte; rifiuta chiavi duplicate o fuori ordine
- Memorizza a ogni intervallo di riavvio la chiave completa e il suffisso incrementale di prefisso, combinando la codifica di interi a lunghezza variabile per ridurre l'overhead dei prefissi ripetuti
- Codifica gli offset in byte dei punti di riavvio con Elias-Fano; il lato di decodifica localizza tramite ricerca binaria su viste senza copia
- La coda include un numero magico, la versione, flag riservati e una verifica di lunghezza; per input troncati, danneggiati o con layout non valido restituisce un errore senza causare un crash
- `get` esegue la ricerca senza allocazioni sull'heap e restituisce uno slice a prestito del valore; fornisce un cursore bidirezionale per la percorrenza in avanti e all'indietro
- Implementazione Rust interamente sicura, senza alcun `unsafe`

## Esempio d'uso

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Scrivere chiavi di oggetti multi-tenant rigorosamente crescenti per ordine di byte.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Verificare senza copia ed eseguire una ricerca puntiforme.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Individuare la prima chiave maggiore o uguale al target e proseguire in avanti.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Descrizione delle interfacce

- `DEFAULT_RESTART_INTERVAL`: costante predefinita per l'intervallo tra i punti di riavvio
- `BlockBuilder`: costruttore di blocchi, che fornisce `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` e `finish_into`
- `BlockRef`: vista di sola lettura senza copia basata su byte serializzati, che fornisce `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` e `iter`
- `Cursor`: cursore bidirezionale, che fornisce `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` e `seek_to_last`
- `common_prefix_len`: calcola tramite istruzioni vettoriali la lunghezza del prefisso condiviso più lungo tra due slice di byte
- `Error`: enumerazione di errori restituita in caso di fallimenti durante la costruzione o la verifica; implementa `Display` e `core::error::Error`
