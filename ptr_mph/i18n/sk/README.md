# ptr_mph

Knihovna minimálneho dokonalého hasovania PtrHash pre statické množiny jedinečných kľúčov, podporuje `no_std` a požičiavanie pohľadov bez kopírovania, kompresiu nadbytočných premápovaní rieši pomocou [eliasfano](https://crates.io/crates/eliasfano), hasovanie bajtových kľúčov zabezpečuje [ihash](https://crates.io/crates/ihash) a zrýchlenie hromadného miešania hasovacích hodnôt aj výpočtu riadiacich hodnôt zaisťuje [fearless_simd](https://crates.io/crates/fearless_simd).

Vhodná pre scenáre so slovníkovými indexmi, statickými smerovacími tabuľkami a čitateľnými snímками kľúč-hodnota, kde je cieľom nízka pamäťová náročnosť a lokalizácia s konštantným časom.

${ ./bench.md }

## Funkcionality

- Používa riadiace hodnoty pevnej šírky a stratégiu nerovnomerného rozdelenia do košov v pomere 60/30; veľké koše sa umiestňujú ako prvé a dopĺňa sa obmedzené vyhnanie metódou cuckoo
- Nadbytočné pozície sa pomocou [eliasfano](https://crates.io/crates/eliasfano) kódujú ako monotónne nerastúca postupnosť a umožňujú dopytovanie bez kopírovania
- Počas zostavovania sa odhaľujú duplicitné hasovacie hodnoty a vstup sa odmieta, čím sa predchádza tichým kolíziám
- Formát serializácie obsahuje magické číslo a kontrolu verzie; počas dekódovania sa prísne overujú počiatočné polia, hranice dĺžky aj rozsah premápovaných hodnôt
- Poskytuje `PtrMphRef` na priame požičiavanie serializovaných bajtov bez dodatočného prideľovania pamäte ani požiadaviek na zarovnanie
- Čistá bezpečná implementácia v Ruste, bez akéhokoľvek `unsafe`

## Ukážka použitia

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Vytvorí tabuľku minimálneho dokonalého hasovania na základe statickej množiny reťazcových kľúčov.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Overí, že každý kľúč je jedinečne mapovaný na pozíciu v rozsahu 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Pomocou SIMD hromadne premieša indexy dopytov.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Priamo zo serializovaných bajtov vytvorí pohľad bez kopírovania.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Popis rozhraní

- `PtrMph`: Tabuľka minimálneho dokonalého hasovania s prístupom k podkladovému úložisku, ktorá poskytuje `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` a `as_ref`
- `PtrMphRef`: Čitateľný pohľad bez kopírovania založený na serializovaných bajtoch alebo `PtrMph`, ktorý poskytuje `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` a `is_empty`
- `Error`: Výčet chýb vracaný pri zlyhaní zostavovania alebo dekódovania, ktorý implementuje `Display` a `core::error::Error`
