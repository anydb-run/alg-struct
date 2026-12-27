# flat_ht

ڈیٹا بیس ہیش جوائن، ہیش ایگریگیشن اور ڈیڈیوپلیکیشن آپریٹرز کے لیے ویکٹر پروبینگ فلیٹ ہیش ٹیبل لائبریری، خالص محفوظ Rust میں نفاز کی گئی ہے اور `no_std` کی حمایت کرتی ہے۔ [fearless_simd](https://crates.io/crates/fearless_simd) کی مدد سے ایک ہی پاس میں 16 کنٹرول بائٹس کی متوازی مطابقت، 7 بٹ فنگر پرنٹس اور 87.5% زیادہ سے زیادہ لوڈ فیکٹر کے ساتھ مل کر کیش ہٹ کثافت کو بہتر بنایا جاتا ہے۔

## خصوصیات

- 16 سلاٹ ویکٹر کنٹرول گروپ: `match_byte` کنٹرول بائٹس کو متوازی فلٹر کرتا ہے، ایک ہی کیش لائن ریڈ سے زیادہ تر غیر مؤثر ڈیٹیکشنز خارج ہو جاتی ہیں
- `FlatMultiMap`: اندرونی انضمام شدہ رائو لسٹ، مختلف ہیش سلاٹس کے لحاظ سے لوڈ کا حساب؛ دہرائے گئے کلیدوں کی جانب جھکاؤ بے معنی توسیع کو متحرک نہیں کرتا، 32 بٹ انڈیکس کی حد سے تجاوز پر واضح ایرر واپس آتا ہے
- `FlatGroupTable`: ہیش ایگریگیشن اور ڈیڈیوپلیکیشن کے لیے مسلسل کثیف گروپ نمبر مختص کرتا ہے؛ کلید ڈیٹا بیرونی کالمی فارمیٹ یا میموری پول بفر میں رہتا ہے، نقل کی ضرورت نہیں
- صفر `unsafe` نفاز، `no_std` کے ساتھ `alloc` کی حمایت

## استعمال کی نمائندگی

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // ہیش جوائن کے تعمیراتی جانب کا ملٹی ویلیو میپ، دہرائے گئے کلیدوں اور خالی قدر والی قطاروں کی حمایت۔
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // ہیش ایگریگیشن اور ڈیڈیوپلیکیشن کا مسلسل گروپ نمبر ٹیبل۔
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

## انٹرفیس کی وضاحت

- `FlatMultiMap` اور `ChainIter`: ملٹی ویلیو رائو لسٹ ہیش ٹیبل اور چین انریٹر، `push_many`، `lookup`، `probe`، `probe_batch`، `clear`، `release` فراہم کرتے ہیں
- `FlatGroupTable`: کثیف گروپ نمبر ہیش ٹیبل، `find`، `find_or_insert`، `clear` فراہم کرتی ہے
- `match_byte`: 16 بائٹ کنٹرول گروپ کا ویکٹر میچنگ فنکشن
- `Error`: انڈیکس حد سے تجاوز ایرر اینوم
