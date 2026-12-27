# ptr_mph

ספריית PtrHash ל-MPH מינימלי מושלם עבור קבוצות מפתחות ייחודיות סטטיות, תומכת ב-`no_std` ובתצוגות השאלה ללא העתקה, משתמשת ב-[eliasfano](https://crates.io/crates/eliasfano) לדחיסת מיפויים חוזרים של גלישות, מספקת גיבוב מפתחות בתים באמצעות [ihash](https://crates.io/crates/ihash), ומאיצה באמצעות [fearless_simd](https://crates.io/crates/fearless_simd) ערבוב גיבובים מרובה וחישוב ערכי הכוונה.

מתאימה לתרחישים כגון אינדוקס של מילונים, טבלאות נתבים סטטיות ונקודות מבט של מפתחות-ערכים קריאות בלבד, שבהם חשוב לצמצם את צריכת הזיכרון ולבצע איתור בזמן קבוע.

${ ./bench.md }

## תכונות

- משתמשת בערכי הכוונה ברוחב קבוע ובאסטרטגיית דליים מוטים 60/30, מציבה קודם את הדליים הגדולים ומשלבת פינוי קוקו מוגבל
- משבצות הגלישה מקודדות באמצעות [eliasfano](https://crates.io/crates/eliasfano) כרצף מונוטוני לא-יורד, ותומכות בשאילתות השאלה ללא העתקה
- בשלב הבנייה מזוהה גיבוב כפול והקלט נדחה, כדי למנוע התנגשויות שקטות
- פורמט הסריאליזציה כולל מספר קסם ובדיקת גרסה; בשלב הפענוח נבדקים בקפדנות שדות הכותרת, גבולות האורך ותחום הערכים של המיפוי מחדש
- מספק את `PtrMphRef` להשאלה ישירה של בתים מסודרים, ללא צורך בהקצאת זיכרון נוספת או בדרישות יישור
- מימוש Rust בטוח לחלוטין, ללא `unsafe`

## דוגמת שימוש

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // בניית טבלת MPH מינימלית מושלמת על בסיס קבוצת מפתחות מחרוזות סטטית.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // אימות שכל מפתח ממופה באופן ייחודי למשבצת בטווח 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // שימוש ב-SIMD לערבוב אצווה של אינדקסי שאילתה.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // בניית תצוגה ללא העתקה ישירות מהבתים המסודרים.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## תיאור הממשק

- `PtrMph`: טבלת MPH מינימלית מושלמת המחזיקה באחסון הבסיסי, ומספקת את `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`
- `PtrMphRef`: תצוגה קריאה בלבד ללא העתקה המבוססת על בתים מסודרים או על `PtrMph`, ומספקת את `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`
- `Error`: אנום שגיאות המוחזר כאשר הבנייה או הפענוח נכשלים, ומיישם את `Display` ואת `core::error::Error`
