# prefix_block

បណ្ណាល័យកូដ-ដេកូដប្លុកតម្រៀបលេខដែលមានចំណុចចាប់ផ្តើមវិញកំណត់បាន និងបន្ថែមសម្គាល់ចាប់ផ្តើម គាំទ្រ `no_std` និងទិដ្ឋភាពសម្រង់មិនមានការច្រាស។

ប្រើ [eliasfano](https://crates.io/crates/eliasfano) សម្រាប់សន្ទស្ញត្រឹមត្រូវអង្គភាពបាយតុងរបស់ចំណុចចាប់ផ្តើមវិញ ប្រើ [fearless_simd](https://crates.io/crates/fearless_simd) សម្រាប់គណនាវិចិត្រអង្គរវាស់ប្រវែងសម្គាល់ចាប់ផ្តើមរួមរវាងគ្លីស្អិតគ្នា សាកសមសម្រាប់ប្លុកទិន្នន័យ SST និងប្លុកមេតាទេទ្រទិន្នន័យវត្ថុ។

${ ./bench.md }

## មុខងារ

- ទាមទារឱ្យគ្លីដែលដាក់ចូលកើនឡើងតាមលំដាប់បាយតុង បដិសេធគ្លីដែលដូចគ្នា ឬមិនតម្រៀបលេខ
- រក្សាទុកគ្លីឯកតា និងត្រង់បន្ថែមសម្គាល់ចាប់ផ្តើមតាមចម្ងាយចាប់ផ្តើមវិញ ជាមួយកូដចំនួនពិសោធន៍ប្រវែងអត់ដើម្បីកាត់បន្ថយការប្រើប្រាស់សម្គាល់ចាប់ផ្តើមដែលអង្គួរ
- ប្រើការប្រើប្រាស់ Elias-Fano សម្រាប់អង្គភាពបាយតុងរបស់ចំណុចចាប់ផ្តើមវិញ ខាងដេកូដកំណត់ទីតាំងតាមរយៈទិដ្ឋភាពមិនមានការច្រាសដោយការស្វែងរកអង្គ
- បញ្ចប់មានអត្ថិសញ្ញា កម្រិត ចារ្យរក្សា និងការផ្ទៀងផ្ទាត់ប្រវែង សម្រាប់ទិន្នន័យដែលកាត់ ខូច ឬមិនសមរិត ត្រឡប់កំហុសដោយមិនបង្កើតបរាជ័យ
- `get` ស្វែងរកដោយមិនមានការចែកផ្នែកឥតបុគ្គល ហើយត្រឡប់ចំណែកតម្លៃសម្រង់ ផ្គៀនជូនអារវាស់ទិសពីរ គាំទ្រការធ្វើដំណើរតាមលំដាប់ និងច្រាសលំដាប់
- ការអនុវត្ត Rust មានសុវត្ថិភាពទាំងស្រុង មិនមាន `unsafe`

## ការបង្ហាញការប្រើ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // ដាក់ចូលគ្លីវត្ថុជាក់លាក់អ្នកប្រើជាច្រើនតាមលំដាប់បាយតុង។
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

  // ផ្ទៀងផ្ទាត់មិនមានការច្រាស និងចាប់ផ្តើមស្វែងរកចំណុច។
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // កំណត់គ្លីដ៏ធំបំផុតស្មើ ឬធំជាងគោលដៅ ហើយធ្វើដំណើរតាមលំដាប់។
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ការពណ្ណន័យមេរៀន

- `DEFAULT_RESTART_INTERVAL`៖ ថេរចម្ងាយចាប់ផ្តើមវិញលំដាប់ដំបូង
- `BlockBuilder`៖ កសាងប្លុក ផ្គៀនជូន `new` `with_restart_interval` `push` `len` `is_empty` `finish` `finish_into`
- `BlockRef`៖ ទិដ្ឋភាពមើលបានតែមិនមានការច្រាស ព្រមួយបាយតុងដែលបានស្រប ផ្គៀនជូន `from_bytes` `len` `is_empty` `restart_interval` `get` `seek` `iter`
- `Cursor`៖ អារវាស់ទិសពីរ ផ្គៀនជូន `valid` `key` `val` `advance` `prev` `seek_to_first` `seek_to_last`
- `common_prefix_len`៖ គណនាប្រវែងសម្គាល់ចាប់ផ្តើមរួមវាស់បំផុតរវាងចំណែកបាយតុងពីរ ដោយប្រើមេរៀនវិចិត្រអង្គ
- `Error`៖ បញ្ជីកំហុសដែលត្រឡប់នៅពេលការកសាង ឬការផ្ទៀងផ្ទាត់មិនបានជោគជ័យ អនុវត្ត `Display` និង `core::error::Error`
