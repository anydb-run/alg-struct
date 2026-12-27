# prefix_block

ไลบรารีเข้ารหัส/ถอดรหัสบล็อกเรียงลำดับแบบค่าเพิ่มคำนำหน้า ณ จุดรีสตาร์ทที่แน่นอน รองรับ `no_std` และมุมมองยืมข้อมูลแบบ zero-copy

ใช้ [eliasfano](https://crates.io/crates/eliasfano) ทำดัชนีออฟเซ็ตไบต์ของจุดรีสตาร์ทแบบกระชับ และใช้ [fearless_simd](https://crates.io/crates/fearless_simd) คำนวณความยาวคำนำหน้าที่คีย์ที่อยู่ติดกันใช้ร่วมกันแบบเวกเตอร์ เหมาะกับบล็อกข้อมูล SST และบล็อกเมตาดาต้าแบบกระชับ

${ ./bench.md }

## คุณสมบัติ

- กำหนดให้คีย์ที่เขียนต้องเพิ่มขึ้นตามลำดับไบต์อย่างเคร่งครัด ไม่ยอมรับคีย์ซ้ำหรือลำดับผิดปกติ
- จัดเก็บคีย์ฉบับเต็ม ณ ช่วงรีสตาร์ทพร้อมส่วนท้ายแบบค่าเพิ่มคำนำหน้า ผสมผสานการเข้ารหัสจำนวนเต็มแบบความยาวแปรผันเพื่อลดภาระคำนำหน้าที่ซ้ำกัน
- เข้ารหัสออฟเซ็ตไบต์ของจุดรีสตาร์ทด้วย Elias-Fano ฝั่งถอดรหัสค้นหาตำแหน่งด้วยวิธีทวิภาคผ่านมุมมอง zero-copy
- ส่วนท้ายประกอบด้วยค่ามหัศจรรย์ (magic number) เวอร์ชัน แฟล็กสำรอง และค่าตรวจสอบความยาว คืนค่าข้อผิดพลาดหากข้อมูลถูกตัดทอน เสียหาย หรือมีโครงสร้างไม่ถูกต้อง โดยไม่ทำให้ระบบล่ม
- `get` ค้นหาโดยไม่จัดสรรหน่วยความจำบน heap และคืนสไลซ์ค่าแบบยืม พร้อมเคอร์เซอร์สองทิศทางที่รองรับการวนซ้ำตามลำดับและย้อนกลับ
- พัฒนาด้วย Rust ปลอดภัยล้วน ไม่ใช้ `unsafe` เลย

## ตัวอย่างการใช้งาน

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // เขียนคีย์อ็อบเจกต์แบบ multi-tenant ที่เพิ่มขึ้นตามลำดับไบต์อย่างเคร่งครัด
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

  // ตรวจสอบความถูกต้องแบบ zero-copy และดำเนินการค้นหาแบบจุด
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // หาตำแหน่งคีย์แรกที่มากกว่าหรือเท่ากับเป้าหมาย แล้ววนซ้ำไปข้างหน้า
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## คำอธิบายอินเทอร์เฟซ

- `DEFAULT_RESTART_INTERVAL`: ค่าคงที่ช่วงรีสตาร์ทเริ่มต้น
- `BlockBuilder`: ตัวสร้างบล็อก มีเมธอด `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: มุมมองอ่านอย่างเดียวแบบ zero-copy บนไบต์ที่เซเรียลไลซ์ มีเมธอด `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: เคอร์เซอร์สองทิศทาง มีเมธอด `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: คำนวณความยาวคำนำหน้าที่ใช้ร่วมกันมากที่สุดระหว่างสไลซ์ไบต์สองชุดด้วยคำสั่งเวกเตอร์
- `Error`: enum ข้อผิดพลาดที่คืนค่าเมื่อก่อสร้างหรือตรวจสอบล้มเหลว อัดimplement `Display` และ `core::error::Error`
