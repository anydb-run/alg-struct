# prefix_block

Knihovna pro kódování a dekódování uspořádaných bloků s deterministickými body restartu a přírůstkovým kódováním předpon, podporující `no_std` a nulpřenosná půjčená zobrazení.

Používá [eliasfano](https://crates.io/crates/eliasfano) ke kompaktnímu indexování posunů v bytech bodů restartu a [fearless_simd](https://crates.io/crates/fearless_simd) k vektorizovanému výpočtu délky společné předpony sousedních klíčů; vhodný pro datové bloky SST a kompaktní bloky metadat objektů.

${ ./bench.md }

## Funkcionality

- Požaduje, aby zapisované klíče rostly v bajtovém pořadí; duplicitní nebo neuspořádané klíče odmítá
- Podle intervalu restartu ukládá úplné klíče a přírůstkové přípony předpon; v kombinaci s kódováním proměnně dlouhých celých čísel snižuje náklady na opakované předpony
- Používá Elias-Fanovo kódování posunů v bytech bodů restartu; dekódovací strana vyhledává binárním vyhledáváním přes nulpřenosné zobrazení
- Na konci obsahuje magické číslo, verzi, rezervované příznaky a kontrolu délky; při oříznutém, poškozeném nebo neplatném vstupu vrátí chybu, místo aby způsobilo pád
- `get` provádí vyhledávání bez alokace na haldě a vrací řez půjčené hodnoty; poskytuje obousměrný kurzor pro procházení vpřed i pozpátku
- Čistě bezpečná implementace v Rustu, nula `unsafe`

## Ukázka použití

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Zapisujte klíče objektů více pronájemců, striktně vzestupně uspořádané podle bajtů.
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

  // Proveďte nulpřenosnou validaci a bodové vyhledávání.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Najděte první klíč větší nebo rovný cíli a projděte dále.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Popis rozhraní

- `DEFAULT_RESTART_INTERVAL`: konstanta výchozího intervalu mezi body restartu
- `BlockBuilder`: tvůrce bloků; poskytuje `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: nulpřenosné pouze-ke-čtení zobrazení založené na serializovaných bytech; poskytuje `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: obousměrný kurzor; poskytuje `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: pomocí vektorových instrukcí vypočítá délku nejdelší společné předpony dvou řezů bajtů
- `Error`: výčet chyb vracený při selhání tvorby nebo validace; implementuje `Display` a `core::error::Error`
