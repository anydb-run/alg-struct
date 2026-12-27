# ptr_mph

Leabharlann phàrantachd foirfe as lugha de PtrHash airson seata stèidhichte de eucharan aon-àireamh, a' toirt taic do `no_std` is seallaidhean as-ghabhal gun chopa, a' cleachdadh [eliasfano](https://crates.io/crates/eliasfano) airson cuibheanachadh ath-rèiteachaidh thar-dhàimh, a' toirt seachad phàrantachd eucharan bhithear tro [ihash](https://crates.io/crates/ihash), 's a' luathachadh measachadh phàrantachd baist is àireamhachadh luachan stiùirich le [fearless_simd](https://crates.io/crates/fearless_simd).

Airson cùisean far a bheil ìmplid air lorg àite le ùine cunbhalach is àite memoigeach ìosal, mar eisimpleir: innseadairean facal-luaidh, clàran-roinne stèidhichte, is bruthadh aon-lughaidh euchair-luach.

${ ./bench.md }

## Feartan

- A' cleachdadh luachan stiùirich le farsaingeachd seasmhach is poileasaidh sùbailte 60/30 airson slocan, le prìoraid slocan mòra is toirt air falbh buitiog fo chrìochan
- Tha suidheachaidhean thar-dhàimh air an codachadh le [eliasfano](https://crates.io/crates/eliasfano) mar shreath mono-tonach neo-lùghdaichte, a' toirt taic do cheistean as-ghabhal gun chopa
- A' lorg pàrantachdan dubhlaichte anns a' chiùbhadh is a' cur dhiòn air an t-urram, gus buaireadh fionala a sheachnadh
- Tha cruth sreathaidh a' toirt a-steach àireamh mhaois is dearbhadh dreach, anns an ìre dhì-chòdachaidh, a' dearbhadh riaghlaidh nan raon-cinn, crìochan fada is raon luachan ath-rèiteachaidh
- A' toirt seachad `PtrMphRef` a nì empriseachd dhìreach air bhitearan sreathaidh, gun roinn memoigeach a bharrachd is gun rùn co-chothromachd
- Cur-a-steach Rust sàbhailte gu tur, gun `unsafe` idir

## Eisimpleir Cleachdaidh

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // A' togal clàr-phàrantachd foirfe as lugha stèidhichte air seata stèidhichte de eucharan facal.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // A' dearbhadh gu bheil gach euchair air a mhapadh gu sònraichte gu suidheachadh ann an 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // A' cleachdadh SIMD airson ceistean innseadh measaichte ann am baist.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // A' togal sealladh gun chopa dìreach bho bhitearan sreathaidh.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Mìneachadh Eadar-aghaidh

- `PtrMph`：clàr-phàrantachd foirfe as lugha a bheir air an stòradh bhun-stuth, a' toirt seachad `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`：sealladh aon-lughaidh gun chopa stèidhichte air bhitearan sreathaidh no `PtrMph`, a' toirt seachad `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`：sreath mhearachd a thillear nuair a thathar a' failligeadh a' ciùbhadh is an dì-chòdachaidh, a' cur an gnìomh `Display` is `core::error::Error`
