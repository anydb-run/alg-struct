# prefix_block

Bibliotecă de codificare/decodificare a blocurilor ordonate incremental, cu prefixe de puncte de repornire deterministe, care suportă `no_std` și vizualizări prin împrumut fără copiere.

Folosește [eliasfano](https://crates.io/crates/eliasfano) pentru a indexa compact offset-urile în octeți ale punctelor de repornire și [fearless_simd](https://crates.io/crates/fearless_simd) pentru a calcula vectorizat lungimea prefixului comun între cheile adiacente; potrivită pentru blocurile de date SST și blocurile compacte de metadate ale obiectelor.

${ ./bench.md }

## Caracteristici

- Cerință strictă ca cheile scrise să fie crescătoare în ordine de octeți; cheile duplicate sau neordonate sunt respinse.
- Stochează cheia completă, precum și sufixul incremental al prefixului, la fiecare interval de repornire, combinând codificarea cu întregi de lungime variabilă pentru a reduce overhead-ul prefixelor repetate.
- Folosește codificarea Elias-Fano pentru offset-urile în octeți ale punctelor de repornire; partea de decodare le localizează prin căutare binară, folosind o vizualizare fără copiere.
- Coada conține un număr magic, versiunea, flag-uri rezervate și o verificare a lungimii; pentru intrări trunchiate, corupte sau cu o structură nevalidă, returnează o eroare în loc să declanșeze o prăbușire.
- `get` efectuează căutarea fără a aloca pe heap și returnează o felie de valori împrumutate; oferă un cursor bidirecțional pentru parcurgere secvențială și inversă.
- Implementare Rust pur sigură, fără `unsafe`.

## Exemplu de utilizare

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Scrie chei de obiecte multi-tenant care cresc strict în ordine de octeți.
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

  // Verifică fără copiere și execută o căutare punctuală.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Localizează prima cheie mai mare sau egală cu ținta și parcurge în continuare.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Descrierea interfețelor

- `DEFAULT_RESTART_INTERVAL`: constantă ce reprezintă intervalul implicit între punctele de repornire.
- `BlockBuilder`: constructor de blocuri, care oferă `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` și `finish_into`.
- `BlockRef`: vizualizare de tip read-only fără copiere, bazată pe octeții serializați, care oferă `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` și `iter`.
- `Cursor`: cursor bidirecțional, care oferă `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` și `seek_to_last`.
- `common_prefix_len`: calculează, pe baza instrucțiunilor vectoriale, lungimea prefixului comun maxim între două felii de octeți.
- `Error`: enumerare de erori returnată în caz de eșec la construire sau verificare, care implementează `Display` și `core::error::Error`.
