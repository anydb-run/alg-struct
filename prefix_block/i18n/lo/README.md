# prefix_block

ໜັງສິມເຂົ້າລະຫັດແລະແຍກລະຫັດບລັອກຈັດລຽງຕາມລຳດັບດ້ວຍສ່ວນເພີ່ມຂອງບູລິມະສິດກ່ອນຈຸດເລີ່ມຕົ້ນຄືນໃໝ່ແບບກຳນົດໄດ້, ຮອງຮັບ `no_std` ແລະ ມຸມມອງການຢືມຂໍ້ມູນແບບບໍ່ມີການກັອບປີ້.

ໃຊ້ [eliasfano](https://crates.io/crates/eliasfano) ເພື່ອສ້າງດັດຊະນີແບບກະທັດຮັດສຳລັບການຍ້າຍໄບຕ໌ຂອງຈຸດເລີ່ມຕົ້ນຄືນໃໝ່, ແລະ ໃຊ້ [fearless_simd](https://crates.io/crates/fearless_simd) ເພື່ອຄຳນວນຄວາມຍາວຂອງບູລິມະສິດທີ່ແບ່ງປັນກັນລະຫວ່າງກີລຽນຂ້າງຄຽງແບບເຊີງເວັກເຕີ, ເໝາະສົມສຳລັບບລັອກຂໍ້ມູນ SST ແລະ ບລັອກເມຕາຂໍ້ມູນຂອງອັບເຈັກແບບກະທັດຮັດ.

${ ./bench.md }

## ຄຸນສົມບັດ

- ກຳນົດໃຫ້ກີລຽນທີ່ຂຽນລົງຕ້ອງເພີ່ມຂຶ້ນຕາມລຳດັບໄບຕ໌ຢ່າງເຂັ້ມງວດ, ປະຕິເສດກີລຽນທີ່ຊ້ຳກັນ ຫຼື ຈັດລຽງບໍ່ຖືກລຳດັບ
- ເກັບກີລຽນຄົບຖ້ວນ ແລະ ສ່ວນຕໍ່ທ້າຍທີ່ເປັນຄ່າສ່ວນເພີ່ມຂອງບູລິມະສິດຕາມຊ່ວງການເລີ່ມຕົ້ນຄືນໃໝ່, ໂດຍປະສານກັບການເຂົ້າລະຫັດຈຳນວນແບບຄວາມຍາວປ່ຽນແປງເພື່ອຫຼຸດຜ່ອນຄ່າໃຊ້ຈ່າຍຈາກບູລິມະສິດທີ່ຊ້ຳກັນ
- ໃຊ້ການເຂົ້າລະຫັດ Elias-Fano ສຳລັບການຍ້າຍໄບຕ໌ຂອງຈຸດເລີ່ມຕົ້ນຄືນໃໝ່, ຝ່າຍທີ່ແຍກລະຫັດກຳນົດຕຳແໜ່ງດ້ວຍວິທີຄົ້ນຫາແບບພົນເສດທາງສອງຜ່ານມຸມມອງການຢືມຂໍ້ມູນແບບບໍ່ມີການກັອບປີ້
- ສ່ວນທ້າຍມີຕົວເລກວິເສດ, ເວີຊັນ, ແຜນກຳກັບ ແລະ ການກວດສອບຄວາມຍາວ, ສຳລັບຂໍ້ມູນທີ່ຖືກຕັດ, ເສຍຫາຍ ຫຼື ມີໂຄງສ້າງບໍ່ຖືກຕ້ອງຈະສົ່ງຄືນຄ່າຂໍ້ຜິດພາດ ແທນທີ່ຈະເຮັດໃຫ້ລະບົບລົ້ມເຫຼວ
- `get` ຄົ້ນຫາໂດຍບໍ່ມີການຈັດສັນໜ່ວຍຄວາມຈຳແບບ heap ແລະ ສົ່ງຄືນຊິບຂອງຄ່າທີ່ຢືມມາ, ພ້ອມທັງສະໜອງເຄີເຊີສອງທິດທາງເພື່ອຮອງຮັບການທ່ອງທ່ຽວທັງແບບຕາມລຳດັບ ແລະ ຍ້ອນກັບ
- ການຈັດເຮັດດ້ວຍ Rust ທີ່ປອດໄພຢ່າງເຕັມທີ່, ບໍ່ມີ `unsafe`

## ຕົວຢ່າງການໃຊ້ງານ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // ຂຽນກີລຽນຂອງອັບເຈັກຫຼາຍລູກຄ້າທີ່ເພີ່ມຂຶ້ນຕາມລຳດັບໄບຕ໌ຢ່າງເຂັ້ມງວດ.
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

  // ກວດສອບແບບບໍ່ມີການກັອບປີ້ ແລະ ດຳເນີນການຄົ້ນຫາຕາມຈຸດ.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // ກຳນົດຕຳແໜ່ງກີລຽນທຳອິດທີ່ຫຼາຍກວ່າ ຫຼື ເທົ່າກັບເປົ້າໝາຍ ແລະ ທ່ອງທ່ຽວໄປທາງຫຼັງ.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ຄຳອະທິບາຍອິນເຕີເຟດ

- `DEFAULT_RESTART_INTERVAL`: ຄ່າຄົງທີ່ຂອງຊ່ວງການເລີ່ມຕົ້ນຄືນໃໝ່ໂດຍປົກກະຕິ
- `BlockBuilder`: ຜູ້ສ້າງບລັອກ, ສະໜອງ `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: ມຸມມອງອ່ານແບບບໍ່ມີການກັອບປີ້ທີ່ອີງໃສ່ໄບຕ໌ທີ່ຖືກຊີຣີໄລ, ສະໜອງ `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: ເຄີເຊີສອງທິດທາງ, ສະໜອງ `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: ຄຳນວນຄວາມຍາວສູງສຸດຂອງບູລິມະສິດທີ່ແບ່ງປັນກັນລະຫວ່າງຊິບໄບຕ໌ສອງອັນໂດຍອີງໃສ່ຄຳສັ່ງເຊີງເວັກເຕີ
- `Error`: ເອນູເມີຣັດຂອງຂໍ້ຜິດພາດທີ່ສົ່ງຄືນເມື່ອການສ້າງ ແລະ ການກວດສອບລົ້ມເຫຼວ, ປະຕິບັດ `Display` ແລະ `core::error::Error`
