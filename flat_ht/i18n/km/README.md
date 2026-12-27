# flat_ht

បណ្ណាល័យតារាងហាសរាបស្បាយវ៉ិចទ័រ សម្រាប់អ៊ុបទ័រភ្ជាប់តាមហាស បូកបញ្ចូលតាមហាស និងលុបចោលតម្លៃដដែលក្នុងមូលដ្ឋានទិន្នន័យ ដែលអនុវត្តដោយ Rust សុវត្ថិភាពសុទ្ធ និងគាំទ្រ `no_std`។ ដោយជំនួយពី [fearless_simd](https://crates.io/crates/fearless_simd) វាអាចផ្គូផ្គងបៃត្រគ្រប់គ្រង 16 តាមពេលវេលាតែមួយ ហើយជាមួយត្រាសម្គាល់ 7 ប៊ីត និងកត្តាបន្ទុកអតិបរមា 87.5% ដើម្បីបង្កើនដង់ស៊ីតេការត្រូវគ្នានៅក្នុងកាស្សេ។

## លក្ខណៈពិសេស

- ក្រុមបៃត្រគ្រប់គ្រងវ៉ិចទ័រ 16 ស្លត៖ `match_byte` តម្រង់បៃត្រគ្រប់គ្រងតាមពេលវេលាតែមួយ ដោយអាចកាត់បន្ថយខ្សែស្វែងរកដែលមិនមានប្រសិទ្ធភាពភាគច្រើនតាមរយៈការអានខ្សែកាស្សេតែមួយដង
- `FlatMultiMap`៖ មានខ្សែសង្វាក់បន្តបន្ទាប់បញ្ចូលក្នុងខ្លួន ដែលរាប់បន្ទុកតាមស្លតហាសនីមួយៗ។ ការផ្អៀងខាងគន្លឹះដដែលមិនបង្កឱ្យមានការពង្រីកទំហំដែលគ្មានន័យទេ ហើយបើលើសដែនកំណត់សូចនាករ 32 ប៊ីត វានឹងត្រឡប់កំហុសយ៉ាងច្បាស់លាស់
- `FlatGroupTable`៖ បែងចែកលេខក្រុមជាប់និងដង់ស៊ីត់សម្រាប់ការបូកបញ្ចូលតាមហាស និងការលុបចោលតម្លៃដដែល ដោយទុកទិន្នន័យគន្លឹះនៅក្នុងកូលែនខាងក្រៅបែបជួរឬក្នុងប៊ូហ្វើរស្តុកមេម៉ូរី ដោយមិនចាំបាច់ចម្លង
- អនុវត្តដោយគ្មាន `unsafe` ទាំងស្រុង ហើយគាំទ្រ `no_std` រួមជាមួយ `alloc`

## ឧទាហរណ៍ប្រើប្រាស់

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // ផែនការតម្លៃច្រើននៅផ្នែកសង់ស្ថានភាពការភ្ជាប់តាមហាស គាំទ្រគន្លឹះដដែល និងខ្សែទិន្នន័យទទេ។
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // តារាងលេខក្រុមជាប់សម្រាប់ការបូកបញ្ចូលតាមហាស និងការលុបចោលតម្លៃដដែល។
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

## ការពិពណ៌នាអំពីអ៊ីនធឺហ្វេស

- `FlatMultiMap` និង `ChainIter`៖ តារាងហាសខ្សែសង្វាក់បន្តបន្ទាប់សម្រាប់ខ្សែទិន្នន័យមានតម្លៃច្រើន និងអ៊ីតេរ៉ាទ័របែបខ្សែសង្វាក់ ដែលផ្តល់ `push_many` `lookup` `probe` `probe_batch` `clear` និង `release`
- `FlatGroupTable`៖ តារាងហាសលេខក្រុមដង់ស៊ីត់ ដែលផ្តល់ `find` `find_or_insert` និង `clear`
- `match_byte`៖ អនុគមន៍ផ្គូផ្គងវ៉ិចទ័រសម្រាប់ក្រុមបៃត្រគ្រប់គ្រង 16 បៃត្រ
- `Error`៖ អង្គភាពបញ្ជីកំហុសសម្រាប់កំហុសដែលសូចនាករបានលើសដែន
