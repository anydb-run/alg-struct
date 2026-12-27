# flat_ht

ຫໍາສະໜາແຜນທີ່ຮາຊ໌ແບບແຜ່ນກວດຫາດ້ວຍເວັກເຕີສຳລັບອອບເຣເຕີການເຊື່ອມຕໍ່ແບບຮາຊ໌, ການລວມຜົນແບບຮາຊ໌ ແລະ ການລຶບຂໍ້ມູນຊ້ຳໃນຖານຂໍ້ມູນ, ດຳເນີນການດ້ວຍ Rust ທີ່ປອດໄພສຸດ ແລະ ຮອງຮັບ `no_std`. ໂດຍອາໄສ [fearless_simd](https://crates.io/crates/fearless_simd) ຈະສາມາດຈັບຄູ່ບາຍຕ໌ຄວບຄຸມ 16 ຕົວໄປພ້ອມກັນໃນເທື່ອດຽວ, ບວກກັບຮອຍນິ້ມ 7 ບິດ ແລະ ຕົວຊີ້ວັດປະລິມານການໃຊ້ງານສູງສຸດ 87.5% ເພື່ອເພີ່ມຄວາມໜາແໜ້ນຂອງການຕົກລົງໃນຄາຊ.

## ຄຸນສົມບັດ

- ກຸ່ມຄວບຄຸມເວັກເຕີ 16 ຊ່ອງ: `match_byte` ຈະກ່ອງບາຍຕ໌ຄວບຄຸມໄປພ້ອມກັນ, ເຊິ່ງການອ່ານແຖວຄາຊພຽງເທື່ອດຽວກໍສາມາດຕັດການກວດຫາທີ່ບໍ່ມີປະໂຫຍດສ່ວນໃຫຍ່ອອກໄປໄດ້
- `FlatMultiMap`: ມີລາຍການເຊື່ອມຕໍ່ແບບປະກອບພາຍໃນ, ຈະນັບປະລິມານການໃຊ້ງານຕາມແຕ່ລະຊ່ອງຮາຊ໌, ການເຄື່ອນໄຫວຂອງກີ່ທີ່ຊ້ຳກັນຈະບໍ່ເຮັດໃຫ້ເກີດການຂະຫຍາຍທີ່ບໍ່ຈຳເປັນ, ແລະ ຖ້າເກີນຂອບເຂດດັດຊະນີ 32 ບິດຈະສົ່ງຄືນຂໍ້ຜິດພາດຢ່າງຊັດເຈນ
- `FlatGroupTable`: ຈັດສັນໝາຍເລກກຸ່ມທີ່ຕໍ່ເນື່ອງແລະໜາແໜ້ນສຳລັບການລວມຜົນແບບຮາຊ໌ ແລະ ການລຶບຂໍ້ມູນຊ້ຳ, ຂໍ້ມູນກີ່ຈະຖືກເກັບໄວ້ໃນຄອລຳແບບນອກ ຫຼື ບັບເຟີຂອງຝາກຄວາມຈຳໂດຍບໍ່ຈຳເປັນຕ້ອງກັອບປີ
- ດຳເນີນການໂດຍບໍ່ໃຊ້ `unsafe` ເລີຍ, ຮອງຮັບ `no_std` ບວກກັບ `alloc`

## ຕົວຢ່າງການໃຊ້ງານ

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // ຝ່າຍສ້າງການເຊື່ອມຕໍ່ແບບຮາຊ໌ໃຊ້ແຜນທີ່ຫຼາຍຄ່າ, ຮອງຮັບກີ່ທີ່ຊ້ຳກັນ ແລະ ແຖວທີ່ເປັນຄ່າຫວ່າງ.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // ແຜນທີ່ໝາຍເລກກຸ່ມທີ່ຕໍ່ເນື່ອງສຳລັບການລວມຜົນແບບຮາຊ໌ ແລະ ການລຶບຂໍ້ມູນຊ້ຳ.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## ຄຳອະທິບາຍອິນເຕີເຟດ

- `FlatMultiMap` ແລະ `ChainIter`: ແຜນທີ່ຮາຊ໌ແບບລາຍການເຊື່ອມຕໍ່ຫຼາຍຄ່າ ແລະ ອິເຕີເຣເຕີແບບເຊື່ອມຕໍ່, ສະໜອງ `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: ແຜນທີ່ຮາຊ໌ແບບໝາຍເລກກຸ່ມທີ່ໜາແໜ້ນ, ສະໜອງ `find`, `find_or_insert`, `clear`
- `match_byte`: ຟັງຊັນກວດຫາເວັກເຕີກຸ່ມຄວບຄຸມ 16 ບາຍຕ໌
- `Error`: ເອັນຢຸມຂໍ້ຜິດພາດຈາກດັດຊະນີເກີນຂອບເຂດ
