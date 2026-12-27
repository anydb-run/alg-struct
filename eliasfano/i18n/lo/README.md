# eliasfano

ຫຼັງຈຳເລັດການເຊີຍອລໄລ ແລະ ຖອດລະຫັດ Elias-Fano ແບບກະທັດຮັດສຳລັບລຳດັບ `u64` ທີ່ເພີ່ມຂຶ້ນແບບບໍ່ຫຼຸດ, ຮອງຮັບ `no_std` ແລະ ມຸມມອງການຢືມຂໍ້ມູນແບບບໍ່ກັອບ, ແລະ ເລັ່ງຄວາມໄວໃນການແຍກ ແລະ ຟື້ນຟູບິດສູງ-ຕ່ຳເປັນກຸ່ມ ໂດຍໃຊ້ [fearless_simd](https://crates.io/crates/fearless_simd).

ເໝາະສົມກັບສະຖານະການຂອງລຳດັບຈຳນວນເຕົ້າທີ່ຈັດລຽງ ເຊິ່ງຮູ້ສຶກໄວຕໍ່ພື້ນທີ່ ເຊັ່ນ: ດັດຊະນີການເລື່ອນຂອງບລັອກ SST ແລະ ລິສຕ໌ກົງກັນຂ້າມ.

${ ./bench.md }

## ຄຸນສົມບັດ

- ການເກັບຂໍ້ມູນແບບປະສົມລະຫວ່າງອາເຣບິດຕ່ຳແບບກະທັດຮັດ ແລະ ບິດໄມໂພບິດສູງແບບໜຶ່ງບິດ, ໃຊ້ພື້ນທີ່ໃກ້ຄຽງກັບຂອບເຂດລຸ່ມທາງທິດສະດີຂໍ້ມູນ
- ກຳນົດໄລຍະຖອດຕົວຊີ້ວັດ `select1`, ຮອງຮັບການອ່ານແບບສຸ່ມໃນເວລາຄົງທີ່ ແລະ ການຄົ້ນຫາຄ່າຕໍ່ໄປໄດ້ໄວ
- ຮູບແບບການເຊີຍອລໄລມີໝາຍເລກວິເສດ ແລະ ການກວດກາເວີຊັນ, ໃນຂັ້ນຕອນຖອດລະຫັດຈະກວດກາຢ່າງເຂັ້ມງວດທັງຄວາມຍາວ, ບິດເຕີມ, ດັດຊະນີກຳນົດໄລຍະ, ຂອບເຂດການເກີນ ແລະ ຄວາມເພີ່ມຂຶ້ນ
- ສະໜອງ `EliasFanoRef` ເພື່ອຢືມບາຍທີ່ຖືກເຊີຍອລໄລໂດຍກົງ, ບໍ່ຈຳເປັນຕ້ອງຈັດສັນໜ່ວຍຄວາມຈຳເພີ່ມ ແລະ ບໍ່ມີຂໍ້ກຳນົດດ້ານການຈັດວາງ
- ການຈັດເຮັດດ້ວຍ Rust ທີ່ປອດໄພສຸດ, ບໍ່ມີ `unsafe` ເລີຍ

## ຕົວຢ່າງການໃຊ້ງານ

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // ສ້າງລຳດັບການເລື່ອນທີ່ເພີ່ມຂຶ້ນແບບບໍ່ຫຼຸດ, ເຊັ່ນ: ຕຳແໜ່ງບລັອກ SST ຫຼື ລິສຕ໌ກົງກັນຂ້າມ.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // ການອ່ານແບບສຸ່ມ ແລະ ການຄົ້ນຫາຄ່າຕໍ່ໄປ.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // ການອ່ານແບບສຸ່ມເປັນກຸ່ມ.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ສ້າງມຸມມອງແບບບໍ່ກັອບໂດຍກົງຈາກບາຍທີ່ຖືກເຊີຍອລໄລ.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ຄຳອະທິບາຍອິນເຕີເຟດ

- `EliasFano`: ໂຄງສ້າງການເຊີຍອລໄລ ແລະ ຖອດລະຫັດທີ່ຄອບຄອງພື້ນທີ່ເກັບຂໍ້ມູນພື້ນຖານ, ສະໜອງ `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: ມຸມມອງອ່ານແບບບໍ່ກັອບ ເຊິ່ງສ້າງຈາກບາຍທີ່ຖືກເຊີຍອລໄລ ຫຼື `EliasFano`, ສະໜອງ `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: ເຄື່ອງມືເດີນຜ່ານທີ່ໄປຕາມລຳດັບຂອງຄ່າທັງໝົດ, ປະຕິບັດຕາມ `Iterator` ແລະ `ExactSizeIterator`
- `Error`: ເອນູເມີຣັດຂອງຂໍ້ຜິດພາດທີ່ສົ່ງຄືນເມື່ອການເຊີຍອລໄລ ຫຼື ການກວດກາລົ້ມເຫຼວ, ປະຕິບັດຕາມ `Display` ແລະ `core::error::Error`
