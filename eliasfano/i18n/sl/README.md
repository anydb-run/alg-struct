# eliasfano

Kompaktna knjižnica za kodiranje in dekodiranje monotono naraščajočih zaporedij `u64`, ki podpira `no_std` in izposoje poglede brez kopiranja ter z [fearless_simd](https://crates.io/crates/fearless_simd) pospešuje množično ločevanje in ponovno sestavljanje nižjih in višjih bitov.

Primerna za urejena zaporedja celih števil, pri katerih je prostor kritičen, kot so indeksi premikov blokov SST in invertni seznam.

${ ./bench.md }

## Značilnosti

- Kombinirano shranjevanje bitno kompaktnega niza nižjih bitov in bitne slike višjih bitov z enojno kodiranjem; poraba prostora je blizu informacijsko-teoretične spodnje meje
- Periodično vzorčenje indeksa `select1`, ki omogoča naključni dostop v konstantnem času in hitro iskanje naslednjega elementa
- Format serializacije vsebuje čarobno številko in preverjanje različice; v fazi dekodiranja se strogo preverjajo dolžina, polnili, indeks vzorcev, meje prelivanja in monotonost
- Zagotavlja `EliasFanoRef` za neposredno izposojo serializiranih bajtov brez dodatne alokacije pomnilnika in zahtev glede poravnave
- Čista varna implementacija v Rustu, brez `unsafe`

## Primer uporabe

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Ustvarite monotono naraščajoče zaporedje premikov, npr. položaje blokov SST ali invertni seznam.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Naključni dostop in iskanje naslednjega elementa.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Množični naključni dostop.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Neposredno ustvarite pogled brez kopiranja iz serializiranih bajtov.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Opis vmesnikov

- `EliasFano`: struktura za kodiranje in dekodiranje z lastnim spodnjim shranjevanjem; zagotavlja `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` in `bits_per_entry`
- `EliasFanoRef`: pogled za branje brez kopiranja na podlagi serializiranih bajtov ali `EliasFano`; zagotavlja `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` in `max_val`
- `Iter`: iterater, ki po vrstnem redu prehaja skozi vse vrednosti; implementira `Iterator` in `ExactSizeIterator`
- `Error`: nabor napak, ki se vrnejo ob neuspehu kodiranja ali preverjanja; implementira `Display` in `core::error::Error`
