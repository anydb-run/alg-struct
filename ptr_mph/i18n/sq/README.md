# ptr_mph

Librari e hasimit minimal perfekt PtrHash për bashkësi statike çelëshash unike, me mbështetje për `no_std` dhe pamje huazuese pa kopjim; përdor [eliasfano](https://crates.io/crates/eliasfano) për të kompresuar ribashkimet e depërtimit, ofron hasjen e çelësave në byte përmes [ihash](https://crates.io/crates/ihash) dhe përshpejton përzjerjen e hasjes në grupe si dhe llogaritjen e vlerave orientuese me ndihmën e [fearless_simd](https://crates.io/crates/fearless_simd).

I përshtatshëm për skenarë si indekset e fjalorëve, tabelat statike të rrugëtimit dhe pamjet e çelës-vlerës të vetëm lexueshme, ku synohen konsumi i ulët i memorisë dhe lokalizimi në kohë konstante.

${ ./bench.md }

## Karakteristikat

- Përdor vlera orientuese me gjerësi fikse dhe strategjinë e ndarjes në kovë me pjerrësi 60/30; kovët e mëdha vendosen të parat, së bashku me dëbimin e kufizuar të zogut kukuvajkë
- Vendet e depërtimit kodohen me [eliasfano](https://crates.io/crates/eliasfano) si një varg monoton jozbritës, duke mbështetur kërkime me huazim pa kopjim
- Gjatë ndërtimit zbulon hasjet e përsëritura dhe i refuzon të dhënat hyrëse, duke shmangur konfliktet e fshehura
- Formati i serializimit përfshin një numër magjik dhe verifikimin e versionit; gjatë dekodimit verifikohen rreptësisht fushat e kokës, kufijtë e gjatësisë dhe diapazoni i vlerave të ribashkimit
- Ofron `PtrMphRef` për të huazuar drejtpërdrejt byte-t e serializuara, pa alokim shtesë memorie dhe pa kërkesa për rreshtim
- Implementim i pastër dhe i sigurt në Rust, pa asnjë `unsafe`

## Shembull përdorimi

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Ndërton një tabelë hasimi minimale perfekte mbi bazën e një bashkësie statike çelëshash vargjesh.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Verifikon se çdo çelësh mapohet në mënyrë unike në një vend ndërmjet 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Përdor SIMD për të përzier në grup indekset e kërkimeve.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Ndërton drejtpërdrejt një pamje pa kopjim nga byte-t e serializuara.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Përshkrimi i ndërfaqes

- `PtrMph`: Një tabelë hasimi minimale perfekte që zotëron ruajtjen bazë dhe ofron `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` dhe `as_ref`
- `PtrMphRef`: Një pamje vetëm lexuese pa kopjim, e bazuar në byte-t e serializuara ose në `PtrMph`, që ofron `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` dhe `is_empty`
- `Error`: Numëruesi i gabimit i kthyer kur ndërtimi dhe dekodimi dështojnë, zbaton `Display` dhe `core::error::Error`
