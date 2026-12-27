# vec_dist

ไลบรารีตัวดำเนินการเวกเตอร์ข้ามแพลตฟอร์มสำหรับการค้นหาเวกเตอร์และการคำนวณระยะทางในฐานข้อมูล พัฒนาด้วย Rust ที่ปลอดภัยโดยสมบูรณ์และรองรับ `no_std` เร่งความเร็วฟังก์ชันแกนกลางคำนวณระยะทางสำหรับข้อมูลทศนิยมและสไลซ์ไบต์ little-endian แบบไม่ต้องคัดลอกข้อมูลด้วย [fearless_simd](https://crates.io/crates/fearless_simd) พร้อมให้การแปลงวอลช์-อาดามาร์แบบเร็วที่ไม่ต้องใช้เมทริกซ์และตัวประมาณค่าการแปลงเป็นค่าไบนารี 1 บิต

## คุณสมบัติ

- ฟังก์ชันแกนกลางคำนวณระยะทาง: ครอบคลุมระยะทางแมนแฮตตัน ระยะทางแบบยุคลิดยกกำลังสอง ระยะทางแบบยุคลิด ผลคูณภายใน ระยะทางโคไซน์ และนอร์มอันดับสอง พร้อมทั้งมีเวอร์ชันไม่ต้องคัดลอกข้อมูลซึ่งอ่านสไลซ์ไบต์ little-endian ได้โดยตรง
- การหมุนเชิงตั้งฉากแบบไม่ใช้เมทริกซ์: `fwht_in_place` ใช้การดำเนินการบัตเตอร์ฟลายแบบเวกเตอร์เพื่อทำ Fast Walsh-Hadamard Transform แบบปรับให้เป็นบรรทัดฐานในตำแหน่งเดิม
- การแปลงเป็นค่าไบนารี 1 บิต: `BinaryQuantizer` และ `BinaryCode` บีบอัดเวกเตอร์มิติสูงด้วยการกลับค่าเครื่องหมายแบบกำหนดได้ร่วมกับการหมุนเชิงตั้งฉาก พร้อมให้ค่าประมาณที่ไม่เอนเอียงของผลคูณภายในและระยะทางแบบยุคลิดยกกำลังสอง
- พัฒนาโดยไม่มี `unsafe` เลย รองรับ `no_std` พร้อม `alloc`

## ตัวอย่างการใช้งาน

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

  // ตัวประมาณค่าการแปลงเป็นค่าไบนารี 1 บิตโดยใช้การหมุนเชิงตั้งฉากแบบไม่ใช้เมทริกซ์
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## คำอธิบายอินเทอร์เฟซ

- `l1_f32` `l2_sq_f32` `l2_f32` `dot_f32` `cosine_f32` `l2_norm_f32`: ฟังก์ชันคำนวณระยะทางสำหรับเวกเตอร์ในรูปแบบสไลซ์
- `l1_f32_le` `l2_sq_f32_le` `dot_f32_le` `cosine_f32_le` `l2_norm_f32_le`: ฟังก์ชันคำนวณระยะทางแบบไม่ต้องคัดลอกข้อมูลสำหรับสไลซ์ไบต์ดิบ little-endian
- `fwht_in_place`: Fast Walsh-Hadamard Transform แบบปรับให้เป็นบรรทัดฐานในตำแหน่งเดิม
- `BinaryQuantizer` และ `BinaryCode`: อินเทอร์เฟซสำหรับการเข้ารหัสและประมาณค่าด้วยการแปลงเป็นค่าไบนารี 1 บิต
- `Error`: enum ข้อผิดพลาดสำหรับกรณีมิติไม่ตรงกัน ความยาวไบต์ไม่ถูกต้อง และเวกเตอร์ว่าง
