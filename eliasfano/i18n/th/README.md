# eliasfano

ไลบรารีเข้ารหัส-ถอดรหัส Elias-Fano แบบกระชับสำหรับลำดับ `u64` ที่ไม่ลดลง (monotone non-decreasing) รองรับ `no_std` และมุมมองแบบยืมข้อมูลโดยไม่คัดลอก (zero-copy) พร้อมเร่งความเร็วการแยกและคืนค่าบิตสูง-ต่ำแบบกลุ่มผ่าน [fearless_simd](https://crates.io/crates/fearless_simd)

เหมาะกับงานที่เน้นประสิทธิภาพการใช้พื้นที่ เช่น ดัชนีออฟเซ็ตบล็อก SST และ inverted list ที่เป็นลำดับจำนวนเต็มเรียงลำดับ

${ ./bench.md }

## คุณสมบัติ

- จัดเก็บด้วยอาร์เรย์บิตระดับต่ำแบบกระชับรวมกับบิตแมปรับระดับสูงที่เข้ารหัสแบบ unary พื้นที่ใกล้เคียงกับขีดจำกัดล่างทางทฤษฎีสารสนเทศ
- สุ่มตัวอย่างดัชนี `select1` เป็นระยะ รองรับ random access แบบเวลาคงที่และการค้นหา successor query อย่างรวดเร็ว
- รูปแบบ serialization ประกอบด้วย magic number และการตรวจสอบเวอร์ชัน ขั้นตอนถอดรหัสตรวจสอบความถูกต้องของค่าความยาว บิต padding ดัชนีตัวอย่าง ขอบเขตการล้น และคุณสมบัติ monotonicity อย่างเข้มงวด
- มี `EliasFanoRef` สำหรับยืมไบต์ที่ serialize แล้วโดยตรง โดยไม่ต้องจัดสรรหน่วยความจำเพิ่มและไม่มีข้อกำหนดด้านการจัดตำแหน่ง
- พัฒนาด้วย Rust แบบ safe ล้วน ไม่ใช้ `unsafe` เลย

## ตัวอย่างการใช้งาน

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // สร้างลำดับออฟเซ็ตที่ไม่ลดลง เช่น ตำแหน่งบล็อก SST หรือ inverted list
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Random access และ successor query
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Random access แบบกลุ่ม
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // สร้างมุมมอง zero-copy จากไบต์ที่ serialize แล้วโดยตรง
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## คำอธิบายอินเทอร์เฟซ

- `EliasFano`: โครงสร้าง codec ที่ครอบครองหน่วยจัดเก็บข้อมูลพื้นฐาน มีเมธอด `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: มุมมองแบบอ่านอย่างเดียว zero-copy ที่สร้างจากไบต์ที่ serialize แล้วหรือจาก `EliasFano` มีเมธอด `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: อิตเทอเรเตอร์สำหรับวนซ้ำค่าทั้งหมดตามลำดับ implement `Iterator` และ `ExactSizeIterator`
- `Error`: enum ของข้อผิดพลาดที่คืนเมื่อการเข้ารหัสหรือการตรวจสอบล้มเหลว implement `Display` และ `core::error::Error`
