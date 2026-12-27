# ptr_mph

`no_std`-i ja null-kopeerimise laenavaateid toetav PtrHash-i minimaalse täiusliku hästitamise teek staatiliste unikaalsete võtmekogumite jaoks, mis kasutab üleujutuse ümbermappimise tihendamiseks [eliasfano](https://crates.io/crates/eliasfano), pakub baitvõtmete hästitamist [ihash](https://crates.io/crates/ihash) kaudu ning kiirendab partiihästitamise segamist ja juhtväärtuste arvutamist [fearless_simd](https://crates.io/crates/fearless_simd) abil.

Sobib sõnastikuindeksite, staatiliste marsruuditaabelite, ainult lugemisega võtm-väärtusmomentide ja muude madala mälukasutuse ning konstantse ajaga asukohamääramise vajadustega rakenduste jaoks.

${ ./bench.md }

## Omadused

- Kasutab fikseeritud laiusega juhtväärtusi ja 60/30 skeemiga viltu jaotatud ämberstrateegiat, kus suured ämbrid paigutatakse esimesena ning neid täiendab piiratud ulatusega koirohi-eemaldus.
- Üleujutusslotsid kodeeritakse [eliasfano](https://crates.io/crates/eliasfano) abil monotoonselt mittekahanevaks järjestuseks ja toetavad null-kopeerimise laenupäringuid.
- Ehitusajal tuvastatakse korduvad hästitused ja sisend lükatakse tagasi, et vältida vaikseid konfliktide tekkimist.
- Seerivorming sisaldab magic-numbrit ja versioonikontrolli; dekodeerimise käigus kontrollitakse rangelt päise välju, pikkusepiire ja ümbermappimisväärtuste vahemikku.
- Pakub `PtrMphRef`-i, mis võimaldab seeritud baite otse laenata, ilma täiendava mälueraldise ja joondusnõueteta.
- Puhtalt ohutu Rust-i rakendus, null `unsafe`-d.

## Kasutusnäide

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Ehitada minimaalse täiusliku hästitustabeli staatiliste string-võtmete kogumist.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Kontrollida, et iga võti mappitakse unikaalselt vahemikku 0..len kuuluvasse slotsi.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Kasutada SIMD-i partiihästituse indeksi segamiseks.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Ehitada null-kopeerimise vaade otse seeritud baitidest.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Liidesed

- `PtrMph`: alusmäluga minimaalse täiusliku hästitustabel, mis pakub `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` ja `as_ref`.
- `PtrMphRef`: seeritud baitide või `PtrMph` põhinev null-kopeerimise ainult lugemisega vaade, mis pakub `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` ja `is_empty`.
- `Error`: ehitamise ja dekodeerimise tõrgete korral tagastatav tõrge-enum, mis rakendab `Display` ja `core::error::Error`.
