# vec_dist

ספריית אופרטורים וקטוריים רב-פלטפורמית המיועדת לחיפוש וקטורי ולחישוב מרחקים במסדי נתונים, הממומשת כולה ב-Rust מאובטחת (safe) ותומכת ב-`no_std`. באמצעות [fearless_simd](https://crates.io/crates/fearless_simd) מאיצה את פונקציות הליבה לחישוב מרחקים של מספרים עשרוניים ופרוסות בתים little-endian ללא העתקה, ומספקת טרנספורמציה מהירה של וולש–הדמארד ללא מטריצות ומעריך לכימות דו-בינארי של ביט אחד.

## תכונות

- פונקציות ליבה למרחק: כוללות מרחק מנהטן, ריבוע מרחק אוקלידי, מרחק אוקלידי, מכפלה סקלרית, מרחק קוסינוס ונורמת L2, וגם גרסאות ללא העתקה הקוראות ישירות פרוסות בתים בפורמט little-endian
- סיבוב אורתוגונלי ללא מטריצות: `fwht_in_place` מבצעת במקום טרנספורמציה מהירה ונורמלית של וולש–הדמארד באמצעות פעולות פרפר וקטוריות
- כימות דו-בינארי של ביט אחד: `BinaryQuantizer` ו-`BinaryCode` משלבים היפוך סימן דטרמיניסטי עם סיבוב אורתוגונלי כדי לדחס וקטורים ממדים גבוהים, ומספקים אומדנים חסרי הטיה למכפלה סקלרית ולריבוע מרחק אוקלידי
- מימוש ללא `unsafe`, תומך ב-`no_std` יחד עם `alloc`

## דוגמת שימוש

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

  // אומדן בכימות דו-בינארי של ביט אחד המבוסס על סיבוב אורתוגונלי ללא מטריצות.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## תיאור הממשקים

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: פונקציות מרחק לוקטורי פרוסות
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: פונקציות מרחק ללא העתקה לפרוסות בתים גולמיים בפורמט little-endian
- `fwht_in_place`: טרנספורמציה מהירה ונורמלית של וולש–הדמארד במקום
- `BinaryQuantizer` ו-`BinaryCode`: ממשקי קידוד והערכה בכימות של ביט אחד
- `Error`: אפיון שגיאות: אי-התאמת ממדים, אורך בתים בלתי חוקי ווקטור ריק
