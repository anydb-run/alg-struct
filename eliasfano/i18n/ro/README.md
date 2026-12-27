# eliasfano

O bibliotecă compactă de codare/decodare Elias-Fano pentru secvențe monoton non-descrescătoare de `u64`, care suportă `no_std` și vizualizări prin împrumut fără copiere, accelerând prin [fearless_simd](https://crates.io/crates/fearless_simd) divizarea și reconstrucția în masă a biților de ordin inferior și superior.

Potrivită pentru scenarii cu secvențe ordonate de întregi sensibile la spațiu, cum ar fi indicii de decalaj ai blocurilor SST și listele inverse.

${ ./bench.md }

## Caracteristici

- Stocare combinată a unui tablou compact pe biți de ordin inferior și a unei hărți de biți de ordin superior codate unar, cu un consum de spațiu apropiat de limita teoretică a informației
- Indexare `select1` cu eșantionare periodică, permițând acces aleatoriu în timp constant și interogări rapide ale succesorului
- Formatul de serializare include un număr magic și verificare a versiunii; în timpul decodării se validează strict lungimea, biții de umplere, indicii de eșantionare, limitele de depășire și monotonia
- Furnizează `EliasFanoRef` pentru a împrumuta direct octeții serializați, fără alocare suplimentară de memorie sau cerințe de aliniere
- Implementare pură și sigură în Rust, fără `unsafe`

## Exemplu de utilizare

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Construiți o secvență monoton non-descrescătoare de decalaje, cum ar fi pozițiile blocurilor SST sau listele inverse.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Acces aleatoriu și interogări ale succesorului.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Acces aleatoriu în masă.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Construiți direct o vizualizare fără copiere din octeții serializați.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Descrierea interfețelor

- `EliasFano`: structură de codare/decodare care deține stocarea de bază și oferă `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: vizualizare de tip read-only fără copiere, bazată pe octeți serializați sau pe un `EliasFano`, care oferă `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: iterator care parcurge toate valorile în ordine, implementând `Iterator` și `ExactSizeIterator`
- `Error`: enumerare de erori returnată în caz de eșec al codării sau al validării, implementând `Display` și `core::error::Error`
