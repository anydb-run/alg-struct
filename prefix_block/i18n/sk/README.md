# prefix_block

Knihovna na kódovanie a dekódovanie usporiadaných blokov s deterministickými bodmi opätovného spustenia a deltovými príponami predpony, podporujúca `no_std` a požičané zobrazenia bez kopírovania.

Používa [eliasfano](https://crates.io/crates/eliasfano) na kompaktné indexovanie bajtových posunov bodov opätovného spustenia a [fearless_simd](https://crates.io/crates/fearless_simd) na vektorové výpočty dĺžky spoločnej predpony susedných kľúčov. Je vhodná pre dátové bloky SST a kompaktné bloky metadát objektov.

${ ./bench.md }

## Funkcie

- Prísne vyžaduje, aby sa zapisované kľúče zoradili podľa rastúceho bajtového poradia; opakované alebo nesprávne zoradené kľúče odmieta.
- Podľa intervalu opätovného spustenia ukladá úplné kľúče a deltové prípony; v kombinácii s celočíselným kódovaním premennej dĺžky znižuje náklady na opakujúce sa predpony.
- Používa Elias-Fanovo kódovanie na bajtové posuny bodov opätovného spustenia; dekódovacia strana ich lokalizuje binárnym vyhľadávaním cez zobrazenie bez kopírovania.
- Na konci obsahuje magické číslo, verziu, rezervované príznaky a kontrolu dĺžky; pri orezanom, poškodenom alebo neplatnom usporiadaní vstupu vráti chybu namiesto pádu programu.
- `get` vykonáva vyhľadávanie bez alokácie v dynamickej pamäti a vráti požičaný rezec hodnoty; obojsmerný kurzor umožňuje postupné aj spätné prechádzanie.
- Čisto bezpečná implementácia v Ruste, bez jediného `unsafe`.

## Ukážka použitia

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Zapisujte viacnájomnícké kľúče objektov striktne zoradené podľa rastúceho bajtového poradia.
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

  // Overenie bez kopírovania a vykonanie bodového vyhľadávania.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Lokalizujte prvý kľúč väčší alebo rovnaký ako cieľ a prejdite smerom ďalej.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Popis rozhrania

- `DEFAULT_RESTART_INTERVAL`：konštanta predvoleného intervalu medzi bodmi opätovného spustenia
- `BlockBuilder`：staviteľ blokov, poskytujúci `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`：iba na čítanie zobrazenie bez kopírovania založené na serializovaných bajtoch, poskytujúce `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`：obojsmerný kurzor, poskytujúci `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`：pomocou vektorových inštrukcií vypočíta dĺžku najdlhšej spoločnej predpony dvoch rezcov bajtov
- `Error`：výčet chýb vracaný pri zlyhaní vytvorenia alebo overenia, implementujúci `Display` a `core::error::Error`
