# ptr_mph

PtrHash – minimalaus tobulo maišavimo biblioteka statiniams unikalų raktų rinkiniams; palaiko `no_std` ir nulinio kopijavimo pasiskolintus vaizdus, [eliasfano](https://crates.io/crates/eliasfano) pagrindu suglaudžia persidengimo persiredamąjį, per [ihash](https://crates.io/crates/ihash) teikia baitinių raktų maišą, o [fearless_simd](https://crates.io/crates/fearless_simd) pagalba spartina grupinį maišų maišymą bei pradinės reikšmės skaičiavimą.

Tinka žodynų indeksavimui, statiniams maršrutų lentelėms, tik skaitymui skirtiems rakto–reikšmės momentiniams vaizdams ir kitoms situacijoms, kuriose siekiama mažo atminties naudojimo bei konstantinio laiko vietos nustatymo.

${ ./bench.md }

## Savybės

- Naudojami fiksuoto pločio pradiniai kodai ir 60/30 posvyrio kibirų strategija, kai didesni kibiri dedami pirmiausia, o persidengimai pašalinami ribotu kukučio išvarymu.
- Persidengimo lizdai [eliasfano](https://crates.io/crates/eliasfano) pagrindu koduojami kaip monotoniškai nemalejanti seka, palaikant nulinio kopijavimo pasiskolintas užklausas.
- Konstravimo metu aptinkami pasikartojantys maišai, todėl įvestis atmetama, išvengiant tylių konfliktų.
- Serijavimo formatas apima maginį skaičių ir versijos patikrą; dekodavimo metu griežtai tikrinami antraštės laukai, ilgio ribos ir persiredamųjų reikšmių intervalas.
- Suteikia `PtrMphRef`, leidžiantį tiesiogiai pasiskolinti serijavimo baitus be papildomo atminties skirstymo ir be išlyginimo reikalavimų.
- Visiškai sauga Rust implementacija, jokių `unsafe` blokų.

## Naudojimo pavyzdys

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Sukurta minimalaus tobulo maišavimo lentelė remiantis statinių eilutės raktų rinkiniu.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Patikrinama, kad kiekvienas raktas būtų vienareikšmiškai atvaizduotas lizdui intervale 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD naudojamas grupiniam užklausų indeksų maišymui.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Nulinio kopijavimo vaizdas kuriamas tiesiogiai iš serijavimo baitų.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Sąsajos aprašymas

- `PtrMph`: minimalaus tobulo maišavimo lentelė, valdanti pagrindinę saugyklą; suteikia metodus `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` ir `as_ref`.
- `PtrMphRef`: nulinio kopijavimo tik skaitymui skirtas vaizdas, grindžiamas serijavimo baitais arba `PtrMph`; suteikia metodus `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` ir `is_empty`.
- `Error`: klaidų pervardis, grąžinamas konstravimo ar dekodavimo nepavykus; įgyvendina `Display` ir `core::error::Error`.
