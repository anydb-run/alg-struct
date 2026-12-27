# prefix_block

Deterministinis atnaujinimo taškų prefiksų inkrementinių tvarkingų blokų kodavimo ir dekodavimo biblioteka, palaikanti `no_std` ir nulinio kopijavimo skolinamų vaizdų.

Naudojama [eliasfano](https://crates.io/crates/eliasfano) kompaktiškam atnaujinimo taškų baitų poslinkių indeksavimui, o [fearless_simd](https://crates.io/crates/fearless_simd) – vektorizuotam gretimų raktų bendro prefikso ilgio skaičiavimui; tinka SST duomenų blokams ir kompaktiškiems objektų metaduomenų blokams.

${ ./bench.md }

## Savybės

- Griežtai reikalaujama, kad rašomi raktai didėtų baitų tvarka; pakartotiniai arba netvarkingi raktai atmetami
- Pagal atnaujinimo intervalą saugomi pilni raktai ir prefiksų inkrementinės priesagos, o kartu su kintamo ilgio sveikųjų skaičių kodavimu sumažinamas pasikartojančių prefiksų sąnaudų kiekis
- Atnaujinimo taškų baitų poslinkiai koduojami Elias-Fano kodu, o dekodavimo pusėje – dvigubai suskirstomi pasitelkiant nulinio kopijavimo vaizdus
- Galyje esantys magiškas skaičius, versija, rezervuoti ženklai ir ilgio patikra užtikrina, kad nukirptai, sugadintai arba netinkamo formato įvesties būtų grąžinta klaida, o ne sukeltas žlugimas
- `get` atlieka paiešką be krūvos atskyrimo ir grąžina skolinamų reikšmių griežinį; dvikryptis žymeklis palaiko tiesinę ir atvirkštinę keliavimą
- Visiškai saugus Rust implementavimas, be nė vieno `unsafe`

## Naudojimo pavyzdys

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Rašomi kelių nuomininkų objektų raktai, griežtai didėjantys baitų tvarka.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // Nulinio kopijavimo patikra ir taškinė paieška.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Rastas pirmas raktas, didesnis arba lygus tikslui, ir tęsiamas keliavimas pirmyn.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Sąsajos aprašymas

- `DEFAULT_RESTART_INTERVAL`: numatytojo atnaujinimo taškų intervalo konstanta
- `BlockBuilder`: bloko konstruotojas, teikiantis `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: serializuotų baitų pagrindu veikiantis nulinio kopijavimo tik skaitymo vaizdas, teikiantis `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: dvikryptis žymeklis, teikiantis `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: remiantis vektorinėmis instrukcijomis apskaičiuoja dviejų baitų griežinių ilgiausio bendro prefikso ilgį
- `Error`: konstravimo ir patikros klaidų atvejais grąžinamas klaidų perėtas, įgyvendinantis `Display` ir `core::error::Error`
