# ptr_mph

ຫ້ອງປະກອບເຮດສ໌ສົມບູນແບບນ້ອຍສຸດ PtrHash ສຳລັບຊຸດກູງກາສະຖາປະທີ່ມີຄວາມໂດດເດັ່ນພຽງໜຶ່ງ, ຮອງຮັບ `no_std` ແລະ ມຸມມອງຍືມແບບບໍ່ມີການກັອບປີ້, ໃຊ້ [eliasfano](https://crates.io/crates/eliasfano) ເພື່ອບີບອັດການປ່ຽນແຈກຈ່າຍຄ່າເກີນ, ສະໜອງການເຮດສ໌ກູງກາແບບບາດໂຕຜ່ານ [ihash](https://crates.io/crates/ihash) ແລະ ໃຊ້ [fearless_simd](https://crates.io/crates/fearless_simd) ເພື່ອເລັ່ງການປະສົມເຮດສ໌ແບບກຸ່ມ ແລະ ການຄຳນວນຄ່າຊີ້ນຳ.

ເໝາະສົມສຳລັບກໍລະນີທີ່ຕ້ອງການໃຊ້ຈຳນວນຄວາມຈຳໜ້ອຍ ແລະ ການຊອກຫາດ້ວຍເວລາຄົງທີ່ ເຊັ່ນ: ດັດຊະນີຄຳສັບ, ແຜນທີ່ເສັ້ນທາງແບບສະຖາປະ ແລະ ສະນັບຄູ່ກູງກາ-ຄ່າແບບອ່ານຢ່າງດຽວ.

${ ./bench.md }

## ຄຸນສົມບັດ

- ໃຊ້ຄ່າຊີ້ນຳທີ່ມີຄວາມກວ້າງຄົງທີ່ ແລະ ຍຸດທະສາດການແບ່ງຖັງແບບອຽງ 60/30, ໂດຍຈັດເກັບຖັງໃຫຍ່ກ່ອນ ແລະ ໃຊ້ການໄລ່ອອກແບບ cuckoo ທີ່ມີຂອບເຂ
- ຊ່ອງເກີນຖືກເຂົ້າລະຫັດໂດຍ [eliasfano](https://crates.io/crates/eliasfano) ເປັນລຳດັບບໍ່ຫຼຸດລົງແບບຕໍ່ເນື່ອງ, ຮອງຮັບການສອບຖາມແບບ zero-copy ໂດຍການກັກ
- ໃນຂັ້ນຕອນສ້າງ ຈະກວດຈັບຮາຊ໌ຊ້ຳ ແລະ ປະຕິເສດຂໍ້ມູນເຂົ້າ, ເພື່ອຫຼີກລ່ຽງການຂັດກັນແບບບໍ່ປະກາດ
- ຮູບແບບການເຊີຣີໄລຼຊ໌ລວມມີໝາຍເລກ magic ແລະ ການກວດສອບເວີຊັນ, ໃນຂັ້ນຕອນ decode ຈະກວດສອບຢ່າງເຂັ້ມງວດຕໍ່ຟີລດ໌ຫົວ, ຂອບເຂດຄວາມຍາວ ແລະ ເຊິ່ງຄ່າທີ່ແປງໃໝ່
- ສະໜອງ `PtrMphRef` ເພື່ອກັກບາຍຕ໌ທີ່ຖືກເຊີຣີໄລຼຊ໌ໂດຍກົງ, ບໍ່ຈຳເປັນຕ້ອງຈັດສັນໜ່ວຍຄວາມຈຳເພີ່ມເຕີມ ແລະ ບໍ່ມີຂໍ້ກຳນົດດ້ານ alignment
- ການຈັດການແບບ Rust ທີ່ປອດໄພສຸດ, ບໍ່ມີ `unsafe` ເລີຍ

## ຕົວຢ່າງການໃຊ້ງານ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // ສ້າງຕາຕະລາງຮາຊສົມບູນແບບນ້ອຍສຸດໂດຍອີງໃສ່ຊຸດກີ່ສະຕຣິງແບບຄົງທີ່.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // ກວດສອບວ່າແຕ່ລະກີ່ແມ່ນແປງໄປຫາຊ່ອງໃນຊ່ວງ 0..len ໂດຍສະເພາະ.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // ໃຊ້ SIMD ເພື່ອສອບຖາມດັດຊະນີແບບກຸ່ມປະສົມ.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // ສ້າງມຸມມອງແບບ zero-copy ໂດຍກົງຈາກບາຍຕ໌ທີ່ຖືກເຊີຣີໄລຼຊ໌.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ຄຳອະທິບາຍອິນເຕີເຟດ

- `PtrMph`: ຕາຕະລາງຮາຊສົມບູນແບບນ້ອຍສຸດທີ່ເປັນເຈົ້າຂອງໜ່ວຍເກັບຂໍ້ມູນພື້ນຖານ, ສະໜອງ `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: ມຸມມອງແບບອ່ານຢ່າງດຽວ zero-copy ທີ່ອີງໃສ່ບາຍຕ໌ທີ່ຖືກເຊີຣີໄລຼຊ໌ ຫຼື `PtrMph`, ສະໜອງ `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: ເອັນູເມີຣັດຂໍ້ຜິດພາດທີ່ສົ່ງຄືນເມື່ອການສ້າງ ແລະ ການ decode ລົ້ມເຫຼວ, ປະຕິບັດ `Display` ແລະ `core::error::Error`
