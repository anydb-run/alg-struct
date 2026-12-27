# eliasfano

Een compacte Elias-Fano-encoderings- en decoderingsbibliotheek voor monotoon niet-afnemende `u64`-reeksen, met ondersteuning voor `no_std` en zero-copy geleende views, en versnelling van batchgewijze splitsing en herstel van hoge en lage bits via [fearless_simd](https://crates.io/crates/fearless_simd).

Geschikt voor ruimtegevoelige scenario's met geordende gehele getallenreeksen, zoals SST-blokoffsetindexen en geïnverteerde lijsten.

${ ./bench.md }

## Kenmerken

- Combineert een bitcompacte lage-bit-array met een unary-gecodeerde hoge-bit-bitmap voor opslag; de ruimte komt dicht in de buurt van de informatietheoretische ondergrens.
- Periodiek gesamplede `select1`-indexen ondersteunen willekeurige toegang in constante tijd en snelle opvolgerzoekopdrachten.
- Het serialisatieformaat bevat een magisch getal en versiecontrole; tijdens het decoderen worden lengte, opvulbits, sample-indexen, overflowgrenzen en monotoniciteit strikt geverifieerd.
- Biedt `EliasFanoRef` om geserialiseerde bytes rechtstreeks te lenen, zonder extra geheugentoewijzing of uitlijningsvereisten.
- Puur veilige Rust-implementatie, zonder `unsafe`.

## Gebruiksvoorbeeld

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Construeer een monotoon niet-afnemende offsetreeks, zoals SST-blokposities of een geïnverteerde lijst.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Willekeurige toegang en opvolgerzoekopdrachten.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Batchgewijze willekeurige toegang.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Construeer direct een zero-copy view vanuit geserialiseerde bytes.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Interfacebeschrijving

- `EliasFano`: Een coderings- en decoderingsstructuur met de onderliggende opslag, die `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` en `bits_per_entry` aanbiedt.
- `EliasFanoRef`: Een zero-copy read-only view gebaseerd op geserialiseerde bytes of een `EliasFano`, die `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` en `max_val` aanbiedt.
- `Iter`: Een iterator die alle waarden in volgorde doorloopt en `Iterator` en `ExactSizeIterator` implementeert.
- `Error`: Een foutenumeratie die wordt geretourneerd bij coderings- of validatiefouten en `Display` en `core::error::Error` implementeert.
