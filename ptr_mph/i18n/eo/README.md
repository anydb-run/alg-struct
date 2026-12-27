# ptr_mph

PtrHash estas minimuma perfekta hasa biblioteko por statikaj kolektoj de unikaj ŝlosiloj, subtenante `no_std` kaj senkopie pruntitajn rigardojn; ĝi uzas [eliasfano](https://crates.io/crates/eliasfano) por kunpremi superfluajn remapojn, provizas bajtan ŝlosilan hasadon per [ihash](https://crates.io/crates/ihash), kaj akcelas amasan hasan miksadon kaj gvidvaloran kalkulon per [fearless_simd](https://crates.io/crates/fearless_simd).

Ĝi taŭgas por scenaroj kiel vortara indekso, statikaj rutableoj kaj legeblaj ŝlosil-valoraĵaj momentbildoj, kiuj postulas malaltan memorokupadon kaj konstanttempan lokalizadon.

${ ./bench.md }

## Trajtoj

- Ĝi uzas gvidvaloron kun fiksa larĝo kaj 60/30-skian kubetigan strategion, antaŭe lokante grandajn kubetojn kaj kombine kun limigita kukaĉa forpelo
- Superfluaj lokoj estas koditaj per [eliasfano](https://crates.io/crates/eliasfano) kiel monotone nekreskanta sekvenco, subtenante senkopie pruntitajn serĉojn
- Dum konstruado ĝi detektas duoblan hasadon kaj rifuzas la enigaĵon, evitante silentajn konfliktojn
- La serialisiga formato inkluzivas magian nombron kaj version kontrolantan; dum malkodado ĝi strikte kontrolas la kapan kampojn, longajn limojn kaj valorintervalon de remapado
- Ĝi provizas `PtrMphRef` por rekte prunti la serialisigitajn bajtojn, sen plia memoralokado aŭ alĝustigaj postuloj
- Tute sekura Rust-implemento, kun nulo `unsafe`

## Ekzemplo de uzo

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Konstruu minimume perfektan hasotabulon surbaze de statika kolekto de ĉenaj ŝlosiloj.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Kontrolu, ke ĉiu ŝlosilo unike mapu al loko en 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Uzu SIMD por amase miksi kaj serĉi indeksojn.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Konstruu senkopie pruntitan rigardon rekte el serialisigitaj bajtoj.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Interfaca priskribo

- `PtrMph`: minimuma perfekta hasotablo posedanta la suban memoron, kiu provizas `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` kaj `as_ref`
- `PtrMphRef`: senkopie pruntita legebla rigardo surbaze de serialisigitaj bajtoj aŭ `PtrMph`, kiu provizas `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` kaj `is_empty`
- `Error`: erara enumo redonata dum konstruaj aŭ malkodaj malsukcesoj, kiu efektivigas `Display` kaj `core::error::Error`
