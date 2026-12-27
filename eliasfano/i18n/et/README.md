# eliasfano

Kompaktne Elias-Fano kodeerimis- ja dekodeerimisraamatukogu monotoonsetele mitteväikenevatele `u64` jadale, mis toetab `no_std`-i ja nullkopeerimisi laenatud vaateid ning kiirendab [fearless_simd](https://crates.io/crates/fearless_simd) abil partiideliste madalate ja kõrgete bitide lahutamist ja taastamist.

Sobib ruumiliselt tundlikele järjestatud täisarvude jadade stsenaariumidele, nagu SST-plokkide niheindeksid ja inversiooniloendid.

${ ./bench.md }

## Omadused

- Bitikompaktne madalate bitide massiiv ja ühendarvukodeeritud kõrgete bitide bitikaardi kombineeritud salvestus, mis läheneb teabe-teoreetilisele alampiirile
- Regulaarne `select1` indeksei valimine, mis võimaldab konstantse ajaga juhuslikku lugemist ja kiireid järgneja päringuid
- Seraliseerimisvorming sisaldab maagilist numbrit ja versioonikontrolli; dekodeerimise etapis kontrollitakse rangelt pikkust, täitebiteid, valimindeksit, ülevoolupiire ja monotoonsust
- Pakub `EliasFanoRef`-i, mis laenab otse seraliseeritud baite ilma täiendava mälueraldise ja joondusnõueteta
- Puhtalt ohutu Rust-i rakendus, ilma ühegi `unsafe`-kasutuseta

## Kasutusnäide

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Looge monotoonset mitteväikenevat nihkejada, näiteks SST-plokkide asukohti või inversiooniloendit.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Juhuslik lugemine ja järgneja päringud.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Partiideline juhuslik lugemine.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Looge nullkopeerimise vaade otse seraliseeritud baitidest.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Liidesed

- `EliasFano`：kodeerimis- ja dekodeerimisstruktuur, mis omab alusandmeid ning pakub meetodeid `from_sorted`、`from_bytes`、`to_bytes`、`encode_to`、`as_ref`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`、`bytes` ja `bits_per_entry`
- `EliasFanoRef`：nullkopeerimise ainult-lugemisvaade seraliseeritud baitide või `EliasFano` põhjal, mis pakub meetodeid `from_bytes`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty` ja `max_val`
- `Iter`：kõiki väärtusi järjest läbiv iterator, mis teostab `Iterator`-it ja `ExactSizeIterator`-it
- `Error`：vigaenum, mida tagastatakse kodeerimis- või kontrollivigade korral ning mis teostab `Display`-t ja `core::error::Error`-it
