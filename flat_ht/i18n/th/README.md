# flat_ht

ไลบรารีตารางแฮชแบบแบนสำหรับการตรวจจับเชิงเวกเตอร์ของตัวดำเนินการเชื่อมโยงแฮช การรวมกลุ่มด้วยแฮช และการกำจัดข้อมูลซ้ำของฐานข้อมูล พัฒนาด้วย Rust ที่ปลอดภัยล้วนและรองรับ `no_std` ด้วยความช่วยเหลือของ [fearless_simd](https://crates.io/crates/fearless_simd) สามารถจับคู่ไบต์ควบคุม 16 ตัวแบบขนานในครั้งเดียว ประกอบกับฟิงเกอร์พรินต์ 7 บิตและอัตราการใช้งานสูงสุด 87.5% ช่วยเพิ่มความหนาแน่นของการจับคู่แคช

## คุณสมบัติ

- กลุ่มควบคุมแบบเวกเตอร์ 16 ช่อง: `match_byte` กรองไบต์ควบคุมแบบขนาน สามารถตัดการตรวจจับที่ไม่เกี่ยวข้องส่วนใหญ่ออกไปได้จากการอ่านแคชไลน์เพียงครั้งเดียว
- `FlatMultiMap`: มีโครงสร้างรายการเชื่อมโยงแบบฝังตัวในตัว ทำสถิติภาระงานตามช่องแฮชที่แตกต่างกัน การเบ้ของคีย์ที่ซ้ำกันจะไม่ทำให้ขยายขนาดโดยไม่จำเป็น และคืนค่าข้อผิดพลาดอย่างชัดเจนเมื่อเกินขีดจำกัดดัชนี 32 บิต
- `FlatGroupTable`: จัดสรรหมายเลขกลุ่มที่ต่อเนื่องและหนาแน่นสำหรับการรวมกลุ่มด้วยแฮชและการกำจัดข้อมูลซ้ำ โดยข้อมูลคีย์จะยังคงอยู่ในคอลัมน์ภายนอกหรือบัฟเฟอร์พูลหน่วยความจำโดยไม่จำเป็นต้องคัดลอก
- พัฒนาโดยไม่ใช้ `unsafe` เลย รองรับ `no_std` พร้อม `alloc`

## ตัวอย่างการใช้งาน

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // การจับคู่หลายค่าสำหรับฝั่งการสร้างการเชื่อมโยงแฮช รองรับคีย์ที่ซ้ำกันและแถวค่าว่าง
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // ตารางหมายเลขกลุ่มที่ต่อเนื่องสำหรับการรวมกลุ่มด้วยแฮชและการกำจัดข้อมูลซ้ำ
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

## คำอธิบายอินเทอร์เฟซ

- `FlatMultiMap` และ `ChainIter`: ตารางแฮชแบบรายการเชื่อมโยงสำหรับแถวหลายค่าและอิตเทอเรเตอร์แบบเชื่อมโยง มี `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: ตารางแฮชสำหรับหมายเลขกลุ่มที่หนาแน่น มี `find`, `find_or_insert`, `clear`
- `match_byte`: ฟังก์ชันจับคู่กลุ่มควบคุมแบบเวกเตอร์ 16 ไบต์
- `Error`: อีนิมสำหรับข้อผิดพลาดกรณีดัชนีเกินขีดจำกัด
