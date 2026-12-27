# flat_ht

Libreria di tabelle hash piatte con sonde vettoriali per operatori di join hash, aggregazione hash e deduplica su database, implementata in Rust completamente sicuro e compatibile con `no_std`. Grazie a [fearless_simd](https://crates.io/crates/fearless_simd), abbinamento parallelo di 16 byte di controllo per singola operazione; fingerprint a 7 bit e fattore di carico massimo dell'87,5% per massimizzare la densità di cache hit.

## Caratteristiche

- Gruppi di controllo vettoriali a 16 slot: `match_byte` filtra in parallelo i byte di controllo; una singola lettura di riga di cache basta a escludere la stragrande maggioranza delle sonde non valide
- `FlatMultiMap`: con liste concatenate di righe incorporate, monitora il carico per slot hash distinti; l'accumulo di chiavi duplicate non provoca espansioni inutili e, al superamento del limite di indici a 32 bit, restituisce un errore esplicito
- `FlatGroupTable`: assegna numeri di gruppo densi e consecutivi per aggregazione hash e deduplica; i dati delle chiavi restano nei buffer a colonne esterni o in memory pool senza necessità di copia
- Implementazione senza `unsafe`, con supporto a `no_std` e `alloc`

## Esempio d'uso

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mappatura multivalore per il lato build del join hash, con supporto per chiavi duplicate e righe con valori nulli.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabella a gruppi consecutivi per aggregazione hash e deduplica.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Descrizione delle interfacce

- `FlatMultiMap` e `ChainIter`: tabella hash con liste concatenate di righe multivalore e iteratori a catena; mettono a disposizione `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: tabella hash a numeri di gruppo densi; mette a disposizione `find`, `find_or_insert`, `clear`
- `match_byte`: funzione di abbinamento vettoriale per gruppi di controllo a 16 byte
- `Error`: enum per errori di superamento del limite di indici
