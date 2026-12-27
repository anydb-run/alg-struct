# ptr_mph

O bibliotecă de hashing perfect minim pentru PtrHash, destinată unei colecții statice de chei unice, care suportă `no_std` și vizualizări de împrumut fără copiere. Utilizează [eliasfano](https://crates.io/crates/eliasfano) pentru a comprima remapările de depășire, oferă hashing pentru chei de biți prin [ihash](https://crates.io/crates/ihash) și accelerează combinarea pe loturi a hash-urilor și calculul valorilor de ghidare cu [fearless_simd](https://crates.io/crates/fearless_simd).

Potrivită pentru scenarii precum indexarea dicționarelor, tabelele de rutare statice și instantaneele de perechi cheie-valoare cu acces doar pentru citire, unde se urmăresc consum redus de memorie și localizare în timp constant.

${ ./bench.md }

## Caracteristici

- Utilizează valori de ghidare de lățime fixă și o strategie de împărțire în containere cu asimetrie 60/30, containerele mari fiind plasate cu prioritate și combinate cu eliminarea limitată de tip cuckoo.
- Sloturile de depășire sunt codificate prin [eliasfano](https://crates.io/crates/eliasfano) ca secvențe monoton non-descrescătoare, permițând interogări prin împrumut fără copiere.
- În timpul construcției, detectează hash-urile duplicate și respinge intrarea, prevenind astfel conflictele silențioase.
- Formatul de serializare include un număr magic și o verificare a versiunii; în timpul decodării, se validează riguros câmpurile de antet, limitele de lungime și domeniul valorilor de remapare.
- Oferă `PtrMphRef` pentru a împrumuta direct biții serializați, fără alocare suplimentară de memorie sau cerințe de aliniere.
- Implementare pură în Rust sigură, fără `unsafe`.

## Exemplu de utilizare

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Construiește o tabelă de hashing perfect minim pe baza unei colecții statice de chei de tip șir de caractere.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifică că fiecare cheie este mapată unic la un slot din intervalul 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Utilizează SIMD pentru a combina pe loturi indicii de interogare.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Construiește direct o vizualizare fără copiere din biții serializați.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Descrierea interfețelor

- `PtrMph`: O tabelă de hashing perfect minim care deține stocarea de bază și oferă `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`.
- `PtrMphRef`: O vizualizare doar pentru citire, fără copiere, bazată pe biți serializați sau pe un `PtrMph`, care oferă `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`.
- `Error`: O enumerare de erori returnată în caz de eșec la construcție sau decodare, care implementează `Display` și `core::error::Error`.
