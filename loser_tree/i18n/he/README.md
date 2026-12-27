# loser_tree

ספריית עץ־מפסידים במערך שטוח, המיועדת למיזוג במנועי אחסון ולמייון חיצוני במסדי נתונים; יישום Rust בטיחותי טהור, נתמך ב־`no_std`, ללא תלויות חיצוניות.

בעוד שערמת בינארית מסורתית דורשת בכל פריקה עד פי שתיים מהשוואות לוגריתמיות, עץ־המפסידים מצמצם את מספר ההשוואות בכל שלב ל־`ceil(log2(k))`, ומכריע בשוויון מפתחות לפי מספר הזרם בסדר עולה — תאימות טבעית לרווח רמות LSM ולמיזוג יציב ב־SQL.

## תכונות

- פריסת מערך רציף שטוח: נשמר מערך אינדקסים של מפסידים בגודל חזקת שתיים בלבד, עם מקומיות מטמון מעולה
- סמנטיקת הכרעה יציבה: במקרים של מפתחות שווים, זרם הקלט בעל המספר הקטן יותר תמיד מקדים יציאה
- החלפה ללא העתקה נוספת: `replace_winner` מבצע פריקה ומילוי מחדש במחזור אחד
- אפס `unsafe` ואפס תלויות, נתמך ב־`no_std` וב־`alloc`

## הדגמת שימוש

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## תיאור ממשק

- `LoserTree::with_ord`: בניית עץ־מפסידים בצורת ערמת־מינימום על בסיס `Ord`
- `LoserTree::new`: בניית עץ־מפסידים על בסיס פונקציית השוואה מותאמת
- `peek_winner`, `replace_winner`, `pop_winner`: צפייה, החלפה ופריקה של המנצח הנוכחי
- `stream_len`, `is_empty`: שאילתת מספר זרמי הקלט ומצב ההתרוקות שלהם
