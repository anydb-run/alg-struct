# prefix_block

ספריית קידוד/פיענוח של בלוקים סדורים ועולים עם קידומת נקודת אתחול חד-משמעית, התומכת ב-`no_std` ובהשאלת תצוגות ללא העתקה.

משתמשת ב-[eliasfano](https://crates.io/crates/eliasfano) כדי לאחסן באופן דחוס את ההזזות בתוך הבתים של נקודות האתחול, וב-[fearless_simd](https://crates.io/crates/fearless_simd) לחישוב וקטורי של אורך הקידומת המשותפת למפתחות סמוכים; מתאימה לבלוקי נתוני SST ולבלוקי מטא-נתונים דחוסים של אובייקטים.

${ ./bench.md }

## תכונות

- נדרש באופן מוחלט שהמפתחות הנכתבים יעלו לפי סדר הבתים; מפתחות כפולים או לא-סדורים יידחו.
- אחסון המפתח המלא וההפרש בין הקידומת לסיומת לפי מרווחי אתחול, בשילוב קידוד מספרים בעלי אורך משתנה כדי להפחית את העומס של קידומות חוזרות.
- השתמשות בקידוד Elias-Fano עבור ההזזות בתוך הבתים של נקודות האתחול; בצד הפיענוח מתבצע חיפוש בינארי באמצעות תצוגה ללא העתקה.
- בסוף נוספים מספר קסם, גרסה, דגלים שמורים וחישוב אימות לאורך; קלט שנחתך, פגום או בעל פריסה בלתי חוקית יחזיר שגיאה ולא יגרום לקריסה.
- `get` מבצע חיפוש ללא הקצאת ערימה ומחזיר פרוסת ערך מושאלת; מספק מחוון דו-כיווני לתמיכה בעריכה סדרית והפוכה.
- מימוש Rust בטוח לחלוטין, ללא אף `unsafe`.

## דוגמת שימוש

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // כתיבת מפתחות אובייקטים של כמה בעלי מניות, העולים באופן מוחלט לפי סדר הבתים.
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

  // אימות ללא העתקה וביצוע חיפוש לפי נקודה.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // איתור המפתח הראשון הגדול או שווה למטרה וסריקה קדימה.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## תיאור הממשק

- `DEFAULT_RESTART_INTERVAL`: קבוע מרווח נקודות האתחול המוגדר מראש.
- `BlockBuilder`: בונה בלוקים, המספק את `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish` ו-`finish_into`.
- `BlockRef`: תצוגה קריאה בלבד ללא העתקה המבוססת על בתים מוסדרים, המספקת את `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek` ו-`iter`.
- `Cursor`: מחוון דו-כיווני, המספק את `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first` ו-`seek_to_last`.
- `common_prefix_len`: חישוב אורך הקידומת המשותפת הארוכה ביותר בין שתי פרוסות בתים באמצעות הוראות וקטוריות.
- `Error`: אשכול שגיאות המוחזר בעת כישלון בבנייה או באימות, ומיישם את `Display` ואת `core::error::Error`.
