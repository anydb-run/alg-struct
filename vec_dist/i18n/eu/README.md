# vec_dist

Bektore-bilaketarako eta datu-baseetako distantzia-kalkulurako plataformarteko bektoreiztutako operadoreen liburutegia; Rust seguruak soilik erabiltzen dituena, eta `no_std` modua onartzen duena. [fearless_simd](https://crates.io/crates/fearless_simd) bidez, puntu flotanteko distantzia-nukleoak eta zero-kopiako txikendi-byte-zatiekakoak azeleratzen ditu; gainera, matrizerik gabeko Walsh-Adamarren transformatzio azkarra eta bit bakarreko binario-kuantizazioko estimatzailea eskaintzen ditu.

## Ezaugarriak

- Distantzia-nukleoak: Manhattan distantzia, euklidear distantziaren karratua, euklidear distantzia, barne-biderkadura, kosinuko distantzia eta 2-normak barne hartzen ditu; halaber, txikendi-byte-zatiak zuzenean irakurtzen dituzten zero-kopiako bertsioak eskaintzen ditu
- Matrizerik gabeko biraketa ortogonala: `fwht_in_place` funtzioak bektoreiztutako operazio mariposa erabiltzen ditu Walsh-Adamarren transformatzio azkar normalizatua bere lekuan gauzatzeko
- Bit bakarreko binario-kuantizazioa: `BinaryQuantizer` eta `BinaryCode` elementuek zeinu-iraulketa determinista eta biraketa ortogonala uztartzen dituzte dimentsio handiko bektoreak konprimitzeko, eta barne-biderkaduraren eta euklidear distantziaren karratuaren estimazio desbideragarririk gabekoak eskaintzen dituzte
- `unsafe` erabilera batere gabe, eta `no_std` modua `alloc` moduarekin batera onartzen du

## Erabilera-adibidea

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // Matrizerik gabeko biraketa ortogonalan oinarritutako bit bakarreko binario-kuantizazioko estimazioa.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Interfazeen deskribapena

- `l1_f32`、`l2_sq_f32`、`l2_f32`、`dot_f32`、`cosine_f32`、`l2_norm_f32`：bektore-sliceen distantzia-funtzioak
- `l1_f32_le`、`l2_sq_f32_le`、`dot_f32_le`、`cosine_f32_le`、`l2_norm_f32_le`：endian txikiko byte gordinen slice-en kopia gabeko distantzia-funtzioak
- `fwht_in_place`：tokian normalizatutako Walsh-Hadamard transformatu azkarra
- `BinaryQuantizer` eta `BinaryCode`：bit bakarreko kuantifikazioaren kodetze- eta estimazio-interfazeak
- `Error`：dimentsioen desadostasunaren, byte-luzera baliogabearen eta bektore hutsaren erroreen enumerazioa
