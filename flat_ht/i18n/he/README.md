# flat_ht

ספריית טבלאות האש השטוחות עם גילוי וקטורי, המיועדת למבצעי חיבור, איגוד והסרת כפילויות לפי האש במסדי נתונים — מימוש Rust נקי ובטוח, התומך ב-`no_std`. באמצעות [fearless_simd](https://crates.io/crates/fearless_simd) מתבצעת התאמה מקבילית של 16 בתים בקרה בו-זמנית, ובשילוב טביעות אצבע בנות 7 סיביות ומקדם עומס מרבי של 87.5% — להעלאת צפיפות פגיעות המטמון.

## תכונות

- קבוצת בקרה וקטורית ב-16 חריצים: `match_byte` מסננת מקבילית את בתים הבקרה, וקריאת שורת מטמון אחת בלבד מספיקה כדי לפסול את רוב ניסיונות הגילוי הלא-תקפים
- `FlatMultiMap`: רשימות קשורות מובנות של שורות, ספירת עומס לפי חריצי האש השונים; הטיה עקב מפתחות חוזרים אינה גורמת להרחבה חסרת משמעות, ומעבר לגבול האינדוקס של 32 סיביות מחזירה שגיאה מפורשת
- `FlatGroupTable`: מקצה מספרי קבוצות רציפים וצפופים לאיגוד והסרת כפילויות לפי האש, תוך שהנתונים נשארים במאגרים חיצוניים בטור או במאגרי זיכרון ללא צורך בהעתקה
- מימוש ללא `unsafe`, תומך `no_std` ו-`alloc`

## דוגמת שימוש

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // מפה רב-ערכית לצד בניית החיבור לפי האש, תומכת במפתחות חוזרים ובשורות בעלות ערך ריק.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // טבלת מספרי קבוצות רציפים לאיגוד והסרת כפילויות לפי האש.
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

## תיאור הממשקים

- `FlatMultiMap` ו-`ChainIter`: טבלת האש עם רשימות קשורות של שורות רב-ערכיות ואיטרטורים מקושרים, מספקים את `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: טבלת האש עם מספרי קבוצות צפופים, מספקת את `find`, `find_or_insert`, `clear`
- `match_byte`: פונקציית התאמה וקטורית לקבוצת בקרה בת 16 בתים
- `Error`: ערכות שגיאות למעבר גבול האינדוקס
