# eliasfano

`u64`-ren segida monotonikoki gorakorrerako Elias-Fano kodeatze-deskodeatze liburutegi trinkoa; `no_std` eta zero-kopia mailegu-ikuspegiak onartzen ditu, eta [fearless_simd](https://crates.io/crates/fearless_simd) bidez azeleratzen ditu bit altu eta baxuen taldeka banaketa eta berreskuratzea.

SST blokeen desplazamendu-indizeetarako, zerrenda alderantzikatuetarako eta espazioarekiko sentikorrak diren beste zenbaki oso ordenatuen segidatarako egokia.

${ ./bench.md }

## Ezaugarriak

- Bit trinkoko baxuen arraya eta kodetze unitarioaren goien bit-maparen konbinazioa erabiltzen du biltegiratzeko; espazioa informazio-teoriaren behe-mugara hurbiltzen da.
- `select1` indizea aldizkako laginketaz gordetzen du; denbora konstanteko ausazko irakurketak eta ondorengoen bilaketa azkarrak ahalbidetzen ditu.
- Serializazio-formatuak magikoa eta bertsio-egiaztapena ditu; deskodeatzean luzera, betetze-bitak, laginketa-indizeak, gaindiabete-mugak eta monotonotasuna zorrotz egiaztatzen ditu.
- `EliasFanoRef` eskaintzen du, serializatutako byteak zuzenean maileguan erabiltzeko, memoria-esleipen edo lerrokatze-eskakizun gehigarririk gabe.
- Rust garbi eta seguruzko inplementazioa, `unsafe` erabili gabe.

## Erabilera-adibidea

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // Eraiki desplazamendu-segida monotonikoki gorakorra, adibidez, SST blokeen kokalekuak edo zerrenda alderantzikatuak.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Ausazko irakurketa eta ondorengoen bilaketa.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Ausazko irakurketa taldeka.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Eraiki zero-kopia ikuspegi bat zuzenean serializatutako byteetatik.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## Interfazeen deskribapena

- `EliasFano`: behe-mailako biltegiratzea duen kodeatze-deskodeatze egitura; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes` eta `bits_per_entry` eskaintzen ditu.
- `EliasFanoRef`: serializatutako byteetan edo `EliasFano` batean oinarritutako zero-kopia irakurketa-soilik ikuspegia; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty` eta `max_val` eskaintzen ditu.
- `Iter`: zenbaki guztiak ordenan zehar iteratzeko iteratzailea; `Iterator` eta `ExactSizeIterator` inplementatzen ditu.
- `Error`: kodeatze- edo egiaztapen-hutsaldetan itzultzen den erroreen enumerazioa; `Display` eta `core::error::Error` inplementatzen ditu.
