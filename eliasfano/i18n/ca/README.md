# eliasfano

Biblioteca compacta de codificació i descodificació Elias-Fano per a seqüències monotòniques no decreixents de `u64`, compatible amb `no_std` i amb vistes d'ús sense còpia, que accelera mitjançant [fearless_simd](https://crates.io/crates/fearless_simd) la divisió i la restauració per lots dels bits de menor i major ordre.

Adequada per a seqüències ordenades d'enters sensibles a l'espai, com ara índexs d'offsets de blocs SST i llistes invertides.

${ ./bench.md }

## Característiques

- Emmagatzematge combinat d'una matriu compacta de bits de menor ordre i un mapa de bits unari de bits de major ordre, amb un consum d'espai proper al límit inferior teòric de la informació.
- Índex `select1` amb mostreig periòdic, que permet lectures aleatòries en temps constant i consultes ràpides del successor.
- Format de serialització amb número màgic i comprovació de versió; durant la descodificació es verifiquen estrictament la longitud, els bits de farciment, els índexs de mostreig, els límits de desbordament i la monotonia.
- Proporciona `EliasFanoRef` per prendre directament prestats les bytes serialitzades, sense necessitat d'al·locació de memòria addicional ni requisits d'alineació.
- Implementació íntegrament segura en Rust, sense cap `unsafe`.

## Exemple d'ús

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Construeixi una seqüència d'offsets monotònica no decreixent, com ara les posicions dels blocs SST o una llista invertida.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Lectura aleatòria i consulta del successor.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Lectura aleatòria per lots.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Construeixi directament una vista sense còpia a partir de les bytes serialitzades.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Documentació de la interfície

- `EliasFano`: estructura de codificació i descodificació que conté l'emmagatzematge subjacent i ofereix `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` i `bits_per_entry`.
- `EliasFanoRef`: vista de només lectura sense còpia basada en bytes serialitzats o en un `EliasFano`, que ofereix `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` i `max_val`.
- `Iter`: iterador que recorre tots els valors en ordre i implementa `Iterator` i `ExactSizeIterator`.
- `Error`: enumeració d'errors retornada quan la codificació o la comprovació fallen, que implementa `Display` i `core::error::Error`.
