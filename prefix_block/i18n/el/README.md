# prefix_block

Καθοριστική βιβλιοθήκη codec ταξινόμητων μπλοκ με prefix-delta σε σημεία επανεκκίνησης, υποστηρίζει `no_std` και zero-copy views δανεισμού.

Χρησιμοποιεί το [eliasfano](https://crates.io/crates/eliasfano) για συμπαγή index-ποίηση των byte offset των σημείων επανεκκίνησης και το [fearless_simd](https://crates.io/crates/fearless_simd) για vectorized υπολογισμό του μήκους κοινής προφίλου γειτονικών κλειδιών, κατάλληλο για data block SST και συμπαγή block μεταδεδομένων αντικειμένων.

${ ./bench.md }

## Χαρακτηριστικά

- Απαιτεί αυστηρά τα κλειδιά γραφής να αυξάνονται σε byte order, απορρίπτοντας διπλώς ή άτακτα κλειδιά
- Αποθηκεύει πλήρη κλειδιά και prefix-delta suffix ανά διαστήματα επανεκκίνησης, σε συνδυασμό με variable-length integer encoding για μείωση του κόστους επαναλαμβανόμενης προφίλου
- Χρησιμοποιεί κωδικοποίηση Elias-Fano για τα byte offset των σημείων επανεκκίνησης, η αποκωδικοποίηση εντοπίζει μέσω zero-copy views και binary search
- Το τέλος περιέχει magic number, version, reserved flags και έλεγχο μήκους, σε πετεμένες, κατεστραμμένες ή άκυρες εισόδους επιστρέφει σφάλμα χωρίς crash
- `get` αναζήτηση χωρίς heap allocation επιστρέφει δανεισμένο value slice, παρέχει bidirectional cursor για forward και reverse διαδίδεξη
- Καθαρή safe Rust υλοποίηση, μηδενικό `unsafe`

## Παράδειγμα χρήσης

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Γράφει κλειδιά multi-tenant αντικειμένων αυξομεντικά σε byte order.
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

  // Επικύρωση zero-copy και point lookup.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Εντοπισμός του πρώτου κλειδιού ≥ target και forward διαδίδεξη.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Περιγραφή διεπαφής

- `DEFAULT_RESTART_INTERVAL`: σταθερά διαστήματος επανεκκίνησης
- `BlockBuilder`: block builder, παρέχει `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: zero-copy read-only view βασισμένο σε serialized bytes, παρέχει `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: bidirectional cursor, παρέχει `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: υπολογισμός του μήκους μέγιστης κοινής προφίλου δύο byte slices μέσω vector instructions
- `Error`: enum σφάλματος που επιστρέφεται σε αποτυχία construction ή validation, υλοποιεί `Display` και `core::error::Error`
