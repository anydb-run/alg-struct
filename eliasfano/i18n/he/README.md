# eliasfano

ספריית קידוד ופירוק דחוסה לרצפי `u64` מונוטוניים לא-יורדים, התומכת ב-`no_std` ובתצוגות השאלה ללא העתקה, ומאיצה באמצעות [fearless_simd](https://crates.io/crates/fearless_simd) את פירוק והשחזור המוני של הביטים הנמוכים והגבוהים.

מתאימה לתרחישים של רצפי מספרים שלמים ממוינים הרגישים למרחב, כגון אינדקסי הזזות של בלוקי SST ורשימות הפוכות.

${ ./bench.md }

## תכונות

- אחסון משולב של מערך ביטים דחוס לביטים הנמוכים ומפת ביטים לביטים הגבוהים בקידוד חד-ערכי, כך שהמרחב קרוב לגבול התחתון של תורת המידע
- אינדקס `select1` עם דגימות תקופתיות, התומך בקריאה אקראית בזמן קבוע ובשאילתת היורש המהירה
- פורמט הסידור כולל סימן זיהוי וביקורת גרסה; בשלב הפירוק נבדקים בקפידה האורך, ביטי המילוי, אינדקסי הדגימה, גבולות השפעול והמונוטוניות
- מספקת `EliasFanoRef` המאפשרת השאלה ישירה של הבתים המסודרים, ללא הקצאת זיכרון נוספת או דרישות יישור
- מימוש Rust בטוח לחלוטין, ללא `unsafe`

## הדגמת שימוש

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // בניית רצף הזזות מונוטוני לא-יורד, כגון מיקומי בלוקי SST או רשימות הפוכות.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // קריאה אקראית ושאלת היורש.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // קריאה אקראית מונית.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // בניית תצוגה ללא העתקה ישירות מהבתים המסודרים.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## תיאור הממשקים

- `EliasFano`: מבנה קידוד ופירוק המחזיק באחסון הבסיסי, המספק את `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry`
- `EliasFanoRef`: תצוגת קריאה-בלבד ללא העתקה המבוססת על בתים מסודרים או על `EliasFano`, המספקת את `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`
- `Iter`: איטרטור העובר על כל הערכים לפי הסדר, מיישם את `Iterator` ו-`ExactSizeIterator`
- `Error`: אמוני של שגיאות המוחזרות כשקידוד או בדיקה נכשלים, מיישם את `Display` ו-`core::error::Error`
