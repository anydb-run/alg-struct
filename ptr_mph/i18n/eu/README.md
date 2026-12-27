# ptr_mph

Giltza estatiko eta bakuneko multzoetarako PtrHashen txantiloi-minimoaren hash biltegia; `no_std` eta zero-kopiatutako mailegu-prestakinak onartzen ditu, [eliasfano](https://crates.io/crates/eliasfano) erabiltzen du gainjartzeen birmapamendua konprimitzeko, [ihash](https://crates.io/crates/ihash) bidez bytezko giltzen hashea eskaintzen du, eta [fearless_simd](https://crates.io/crates/fearless_simd) erabiliz piloko hash nahastea eta balio gidariak kalkulatzea azeleratzen du.

Hiztegi-indizeetarako, bideratze-taula estatikoetarako eta irakurketa-soilik dituzten giltza-balio bideoetarako egokia, memoria-kostu baxuaren eta denbora konstanteko kokapenaren bila.

${ ./bench.md }

## Ezaugarriak

- Zabalera finkoko balio gidariak eta 60/30 desorekatutako ontziratze-estrategia erabiltzen ditu; ontzi handiak lehenik kokatzen dira, eta mugatutako cuckoo-kanporatzearekin batera.
- Gainjartze-zuloak [eliasfano](https://crates.io/crates/eliasfano) bidez kodetzen dira sekuentzia monotonikoki beherakorra ez den gisa, eta zero-kopiatutako mailegu-kontsultak onartzen ditu.
- Konstrukzio-fasean hashe bikoitzak detektatzen eta sarrera baztertzen ditu, isileko talkak saihesteko.
- Serializazio-formatuak magia-zenbakia eta bertsio-egiaztapena barne hartzen ditu; deskodetze-fasean buruko eremuak, luzera-mugak eta birmapamenduen balio-eremua zorrotz egiaztatzen dira.
- `PtrMphRef` eskaintzen du, serializatutako byteak zuzenean maileguan erabiltzeko, memoria-esleipen edo lerrokatze-eskaera gehigarririk gabe.
- Rust garbi eta seguruzko inplementazioa, `unsafe` gabe.

## Erabilera-adibidea

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Giltza kate estatikoen multzo baten oinarri, txantiloi-minimoaren hash taula bat eraiki.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Giltza bakoitza 0..len tarteko zulo batera bakarrik mapeatzen dela egiaztatu.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD erabiliz, kontsulta-indizeak piloko nahastea egin.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Zuzenean serializatutako byteetatik zero-kopiatutako prestakina eraiki.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Interfazearen deskribapena

- `PtrMph`: behe-mailako biltegiratzea duen txantiloi-minimoaren hash taula; `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` eta `as_ref` eskaintzen ditu.
- `PtrMphRef`: serializatutako byteetan edo `PtrMph` batean oinarritutako irakurketa-soilik eta zero-kopiatutako prestakina; `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` eta `is_empty` eskaintzen ditu.
- `Error`: konstrukzioaren edo deskodetzearen hutsaldietan itzultzen den erroreen enumerazioa; `Display` eta `core::error::Error` inplementatzen ditu.
