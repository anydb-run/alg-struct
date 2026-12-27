# ptr_mph

ไลบรารี PtrHash สำหรับแฮชสมบูรณ์แบบที่เล็กที่สุด (minimal perfect hash) ที่ออกแบบมาสำหรับชุดคีย์คงที่ที่ไม่ซ้ำกัน รองรับ `no_std` และมุมมองแบบ zero-copy โดยใช้ [eliasfano](https://crates.io/crates/eliasfano) บีบอัดการจับคู่ซ้ำที่ล้น ใช้ [ihash](https://crates.io/crates/ihash) ในการแฮชคีย์ระดับไบต์ และใช้ [fearless_simd](https://crates.io/crates/fearless_simd) เร่งการผสมแฮชแบบกลุ่มและการคำนวณค่าชี้นำ

เหมาะสำหรับใช้งานที่ต้องการใช้หน่วยความจำต่ำและค้นหาด้วยเวลาคงที่ เช่น ดัชนีพจนานุกรม ตารางกำหนดเส้นทางแบบคงที่ และชุดข้อมูลคีย์-ค่าแบบอ่านอย่างเดียว

${ ./bench.md }

## คุณสมบัติ

- ใช้ค่าชี้นำความกว้างคงที่พร้อมกลยุทธ์การแบ่งบัคเก็ตแบบเอนเอียง 60/30 โดยจัดวางบัคเก็ตขนาดใหญ่ก่อนและใช้การขับไล่แบบ cuckoo ที่มีขอบเขตจำกัด
- สล็อตที่ล้นถูกเข้ารหัสเป็นลำดับที่ไม่ลดลงด้วย [eliasfano](https://crates.io/crates/eliasfano) ซึ่งรองรับการค้นหาแบบ zero-copy
- ตรวจจับการแฮชซ้ำในขั้นตอนการสร้างและปฏิเสธข้อมูลนำเข้า เพื่อหลีกเลี่ยงการชนกันโดยไม่รู้ตัว
- รูปแบบการเซอเรียไลซ์ประกอบด้วยหมายเลขเวทมนตร์และเวอร์ชันสำหรับการตรวจสอบ โดยในขั้นตอนการถอดรหัสจะตรวจสอบฟิลด์ส่วนหัว ขอบเขตความยาว และช่วงค่าของการจับคู่ซ้ำอย่างเข้มงวด
- มี `PtrMphRef` สำหรับกู้ยืมไบต์ที่เซอเรียไลซ์โดยตรง โดยไม่ต้องจัดสรรหน่วยความจำเพิ่มเติมและไม่มีข้อกำหนดด้านการจัดตำแหน่ง
- เป็นการนำไปใช้ด้วยภาษา Rust ที่ปลอดภัยโดยสมบูรณ์ ไม่มีการใช้ `unsafe`

## ตัวอย่างการใช้งาน

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // สร้างตารางแฮชสมบูรณ์แบบที่เล็กที่สุดจากชุดคีย์สตริงคงที่
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // ตรวจสอบว่าแต่ละคีย์จับคู่กับสล็อตในช่วง 0..len เพียงค่าเดียว
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // ใช้ SIMD เพื่อผสมดัชนีการค้นหาแบบกลุ่ม
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // สร้างมุมมองแบบ zero-copy จากไบต์ที่เซอเรียไลซ์โดยตรง
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## คำอธิบายอินเทอร์เฟซ

- `PtrMph`: ตารางแฮชสมบูรณ์แบบที่เล็กที่สุดที่ครอบครองหน่วยความจำพื้นฐาน ให้บริการเมธอด `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: มุมมองแบบอ่านอย่างเดียวที่เป็น zero-copy ซึ่งสร้างจากไบต์ที่เซอเรียไลซ์หรือ `PtrMph` ให้บริการเมธอด `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: enum ของข้อผิดพลาดที่ส่งคืนเมื่อการสร้างหรือการถอดรหัสล้มเหลว ซึ่ง implement `Display` และ `core::error::Error`
