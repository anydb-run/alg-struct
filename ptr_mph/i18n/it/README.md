# ptr_mph

Libreria di hashing perfetto minimo PtrHash per insiemi statici di chiavi uniche, con supporto a `no_std` e viste di prestito senza copia; utilizza [eliasfano](https://crates.io/crates/eliasfano) per comprimere le riassegnazioni di overflow, fornisce l'hashing delle chiavi a livello di byte tramite [ihash](https://crates.io/crates/ihash) e accelera la miscelazione degli hash in batch e il calcolo dei valori guida grazie a [fearless_simd](https://crates.io/crates/fearless_simd).

Adatta a scenari come indici per dizionari, tabelle di routing statiche e snapshot di chiavi-valori di sola lettura, in cui si ricercano un basso utilizzo di memoria e un posizionamento a tempo costante.

${ ./bench.md }

## Caratteristiche

- Adotta valori guida a larghezza fissa e una strategia di bucketing sbilanciata 60/30, con priorità di posizionamento per i bucket di grandi dimensioni e espulsione limitata tramite cuckoo.
- Le slot di overflow sono codificate con [eliasfano](https://crates.io/crates/eliasfano) come sequenza monotona non decrescente, consentendo query tramite prestito senza copia.
- Durante la fase di costruzione rileva gli hash duplicati e rifiuta l'input, evitando conflitti silenziosi.
- Il formato di serializzazione include un numero magico e una verifica della versione; durante la decodifica vengono controllati rigorosamente i campi dell'intestazione, i limiti di lunghezza e il dominio dei valori di riassegnazione.
- Fornisce `PtrMphRef` per prestare direttamente i byte serializzati, senza allocazioni di memoria aggiuntive né requisiti di allineamento.
- Implementazione interamente sicura in Rust, senza alcun `unsafe`.

## Esempio d'uso

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Costruisce una tabella di hashing perfetto minimo basata su un insieme statico di chiavi stringa.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifica che ogni chiave sia mappata in modo univoco a una slot nell'intervallo 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Utilizza SIMD per miscelare in batch gli indici delle query.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Costruisce una vista senza copia direttamente dai byte serializzati.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Descrizione delle interfacce

- `PtrMph`: tabella di hashing perfetto minimo che detiene l'archiviazione sottostante; fornisce `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` e `as_ref`.
- `PtrMphRef`: vista di sola lettura senza copia basata su byte serializzati o su un `PtrMph`; fornisce `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` e `is_empty`.
- `Error`: enum degli errori restituiti in caso di fallimento durante la costruzione o la decodifica; implementa `Display` e `core::error::Error`.
