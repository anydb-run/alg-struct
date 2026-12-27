# ptr_mph

Una biblioteca de hash perfecte mínim PtrHash per a conjunts estàtics de claus úniques, compatible amb `no_std` i amb vistes d'emprèstec sense còpia; comprimeix les reassignacions de desbordament amb [eliasfano](https://crates.io/crates/eliasfano), ofereix hash de claus de bytes amb [ihash](https://crates.io/crates/ihash) i accelera la barreja de hash en lots i el càlcul dels valors guia amb [fearless_simd](https://crates.io/crates/fearless_simd).

Adecuada a escenaris com índexs de diccionaris, taules d'enrutament estàtiques i instantànies de clau-valor de només lectura que prioritzen un baix consum de memòria i una localització en temps constant.

${ ./bench.md }

## Funcionalitats

- Utilitza valors guia d'amplada fixa i una estratègia de distribució en galledes amb un desequilibri de 60/30; les galledes grans s'assignen primerament i es combinen amb una expulsió de cucut amb límit superior.
- Els espais de desbordament es codifiquen amb [eliasfano](https://crates.io/crates/eliasfano) com a seqüència monòtona no decreixent, i admeten consultes d'emprèstec sense còpia.
- Durant la construcció es detecten hash duplicats i es rebutja l'entrada per evitar conflictes silenciosos.
- El format de serialització inclou una màgia i una comprovació de versió; durant la deserialització es validen estrictament els camps del capçal, els límits de longitud i els intervals de valors reassignats.
- Ofereix `PtrMphRef` per prendre directament els bytes serialitzats en emprèstec, sense necessitat d'al·locació de memòria addicional ni requisits d'alineació.
- Implementació en Rust totalment segura, sense cap `unsafe`.

## Exemple d'ús

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Construeix una taula de hash perfecte mínim a partir d'un conjunt estàtic de claus de cadena.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Comprova que cada clau es mapeja de manera única a un espai dins de 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Utilitza SIMD per barrejar en lots els índexs de consulta.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Construeix directament una vista sense còpia a partir dels bytes serialitzats.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Descripció de les interfícies

- `PtrMph`: taula de hash perfecte mínim que gestiona l'emmagatzematge subjacent i ofereix `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` i `as_ref`.
- `PtrMphRef`: vista de només lectura sense còpia basada en bytes serialitzats o en un `PtrMph`, que ofereix `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` i `is_empty`.
- `Error`: enumeració d'errors retornada quan fallen la construcció o la deserialització; implementa `Display` i `core::error::Error`.
