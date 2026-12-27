# vec_dist

ຫໍ່ລະບົບຕົວປະຕິບັດການແບບເວັກເຕີຂ້າມແພລດຟອມ ສຳລັບການຄົ້ນຫາເວັກເຕີ ແລະ ການຄຳນວນໄລຍະຫ່າງໃນຖານຂໍ້ມູນ, ຕັ້ງຂຶ້ນດ້ວຍ Rust ແບບປອດໄພສຸດ ແລະ ຮອງຮັບ `no_std`. ໃຊ້ [fearless_simd](https://crates.io/crates/fearless_simd) ເພື່ອເລັ່ງຄວາມໄວໃຫ້ຟັງຊັນຫຼັກຄຳນວນໄລຍະຫ່າງແບບຈຸດທົດສ່ວນ ແລະ ແບບອ່ານສະແລຊ໌ໄບຕ໌ little-endian ທີ່ບໍ່ຕ້ອງກັອບປີ, ພ້ອມທັງສະໜອງການແປງ Walsh–Hadamard ແບບໄວທີ່ບໍ່ໃຊ້ເມທຣິກ ແລະ ຕົວປະມານການເຮັດຄວາມເປັນເບດສອງຄ່າໜຶ່ງບິດ.

## ຄຸນສົມບັດ

- ຟັງຊັນຫຼັກຄຳນວນໄລຍະຫ່າງ: ກວດສອບໄລຍະຫ່າງ Manhattan, ໄລຍະຫ່າງເອີຄລິດກຳລັງສອງ, ໄລຍະຫ່າງເອີຄລິດ, ຜົນຄູນຈຸດ, ໄລຍະຫ່າງ cosine ແລະ ໄນ໌ໄມກຣັດຂັ້ນສອງ, ພ້ອມທັງສະໜອງເວີຊັນທີ່ອ່ານສະແລຊ໌ໄບຕ໌ little-endian ໂດຍກົງ ທີ່ບໍ່ຕ້ອງກັອບປີ
- ການໝູນແບບອອກໂທກອນທີ່ບໍ່ໃຊ້ເມທຣິກ: `fwht_in_place` ໃຊ້ການດຳເນີນການແບບກະເປົ໋າທີ່ເຮັດເປັນເວັກເຕີ ເພື່ອເຮັດການແປງ Walsh–Hadamard ແບບໄວ ແລະ ປັບໃຫ້ເປັນມາດຕະຖານໃນບ່ອນ
- ການເຮັດຄວາມເປັນເບດສອງຄ່າໜຶ່ງບິດ: `BinaryQuantizer` ແລະ `BinaryCode` ນຳການກັ້ນສັນຍານແບບກຳນົດໄວ້ລ່ວງໜ້າ ແລະ ການໝູນແບບອອກໂທກອນມາປະສົມກັນ ເພື່ອບີບອັດເວັກເຕີມິຕິສູງ, ແລະ ສະໜອງການປະມານຜົນຄູນຈຸດ ແລະ ໄລຍະຫ່າງເອີຄລິດກຳລັງສອງທີ່ບໍ່ມີຄວາມເຄາະ
- ຕັ້ງຂຶ້ນໂດຍບໍ່ໃຊ້ `unsafe` ເລີຍ, ຮອງຮັບ `no_std` ບວກກັບ `alloc`

## ຕົວຢ່າງການໃຊ້ງານ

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

  // ການປະມານດ້ວຍການເຮັດຄວາມເປັນເບດສອງຄ່າໜຶ່ງບິດ ໂດຍອີງໃສ່ການໝູນແບບອອກໂທກອນທີ່ບໍ່ໃຊ້ເມທຣິກ.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## ຄຳອະທິບາຍອິນເຕີເຟດ

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: ຟັງຊັນຄຳນວນໄລຍະຫ່າງຂອງເວັກເຕີແບບສະແລຊ໌
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: ຟັງຊັນຄຳນວນໄລຍະຫ່າງແບບບໍ່ຕ້ອງກັອບປີ ສຳລັບສະແລຊ໌ໄບຕ໌ດິບ little-endian
- `fwht_in_place`: ການແປງ Walsh–Hadamard ແບບໄວ ແລະ ປັບໃຫ້ເປັນມາດຕະຖານໃນບ່ອນ
- `BinaryQuantizer` ແລະ `BinaryCode`: ອິນເຕີເຟດສຳລັບການເຂົ້າລະຫັດ ແລະ ການປະມານດ້ວຍການເຮັດຄວາມເປັນເບດໜຶ່ງບິດ
- `Error`: ເອັນຢູເມີສຳລັບຂໍ້ຜິດພາດຈາກມິຕິທີ່ບໍ່ກົງກັນ, ຄວາມຍາວຂອງໄບຕ໌ທີ່ບໍ່ຖືກຕ້ອງ ແລະ ເວັກເຕີວ່າງ
