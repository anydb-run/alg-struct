# eliasfano

Leabharlann chódúcháin/athchódúcháin dlúith do sheichimh `u64` monotónacha neamh-íonghrafacha, a thacaíonn le `no_std` agus le radhairc fiachta gan chóipeáil, agus a luasóidh [fearless_simd](https://crates.io/crates/fearless_simd) le scaoladh agus athchóireáil bhaisc na mbitkan uas agus ísle.

Oiriúnach do chásanna seichimh slánuimhear ordaithe spás-tábhachtach, mar shampla innéacsanna díoblacha bloic SST agus liostaí inbhéartaithe.

${ ./bench.md }

## Cnithe

- Stóráil chomhcheangailte d'ailíní bitanna dlúith ísle agus léaráidí bitanna uaschodaithe go haonairí, le spás gar don teorainn íochtarach teoiric na n-eolas
- Samhlú rialta ar innéacsacha `select1`, ag tacaíocht le léamh randamach ama tairimigha agus le ceist ghasta eileachta
- Foirmát sreabhsraithe le huimhir draíochta agus fíorú leathoibre; fíorófar go docht faid, bitanna líonta, innéacsacha sampla, srianta sárach, agus monotóneacht sa chéim dhíchódú
- Soláthraíonn `EliasFanoRef` fiach díreach ar na bithe sreabhsraithe gan dáileadh cuimhne breise ná riachtan comhghreimnithe
- Cumadh Rust slán iomlán, gan aon `unsafe`

## Sampla Úsáide

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Cruthaigh seicheamh díblacha monotónach neamh-íonghrafach, mar shuíomhanna bloic SST nó liostaí inbhéartaithe.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Léamh randamach agus ceist eileachta.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Léamh randamach baisc.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Cruthaigh radharc gan chóipeáil go díreach ón mbith sreabhsraithe.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Míniú Ardaí

- `EliasFano`: struchtúr códúcháin/athchódúcháin a bhfuil stóráil bhunúsach aige, a sholáthraíonn `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: radharc gan chóipeáil ar leithchaint amháin bunaithe ar bhith sreabhsraithe nó ar `EliasFano`, a sholáthraíonn `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: aitritheoir a shiaraíonn gach luach in ord, a choinníonn `Iterator` agus `ExactSizeIterator`
- `Error`: an luach a fhaightear nuair a theipeann ar chódú nó ar fhíorú, a choinníonn `Display` agus `core::error::Error`
