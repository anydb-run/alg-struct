# ptr_mph

បណ្ណាល័យ PtrHash សម្រាប់ការហាសល្អឥតខ្ចោះអប្បបរមាលើសំណុំគន្លឹះថេរដែលមិនមានការដដែលគ្នា គាំទ្រ `no_std` និងទិដ្ឋភាពខ្ចីដោយមិនចាំបាច់ចម្លងទិន្នន័យ ប្រើ [eliasfano](https://crates.io/crates/eliasfano) សម្រាប់បង្រួមការផ្លាស់ប្តូរទីតាំងពេលលង់ ផ្តល់ការហាសគន្លឹះបៃតតតាមរយៈ [ihash](https://crates.io/crates/ihash) និងប្រើ [fearless_simd](https://crates.io/crates/fearless_simd) ដើម្បីពន្លឿនការលាយហាសជាក្រុម និងការគណនាតម្លៃណែនាំ។

ស័ក្តិសមសម្រាប់ស្ថានភាពដែលតម្រូវឱ្យប្រើអង្គចងចាំតិច និងស្វែងរកទីតាំងក្នុងពេលថេរ ដូចជាសន្ទស្សន៍សព្វពាក្យ តារាងផ្លូវថេរ និងស្នាប់គន្លឹះ-តម្លៃដែលអាចអានបានតែប៉ុណ្ណោះ។

${ ./bench.md }

## លក្ខណៈពិសេស

- ប្រើតម្លៃណែនាំទំហំថេរ និងយុទ្ធសាស្ត្របែងចែកធុងដោយមានភាពលម្អៀង 60/30 ដោយផ្តល់អាទិភាពដាក់ធុងធំ ហើយបំពេញជាមួយការបណ្តេញកូកូលដែលមានដែនកំណត់។
- ស្លត់លង់ត្រូវបានអ៊ិនកូដជាវគ្គមិនថយចុះតាមលំដាប់ដោយប្រើ [eliasfano](https://crates.io/crates/eliasfano) គាំទ្រការស្វែងរកដោយខ្ចីដោយមិនចាំបាច់ចម្លងទិន្នន័យ។
- ក្នុងដំណាក់កាលសង់ស្ថាបនា ស្វែងរកការហាសដដែលគ្នា និងបដិសេធទិន្នន័យចូល ដើម្បីជៀសវាងការប៉ះទង្គិចដោយមិនប្រកាស។
- ទម្រង់សេរីយ៉ាល់ការរួមមានលេខម៉ាជីក និងការផ្ទៀងផ្ទាត់កំណែ ក្នុងដំណាក់កាលវិភាគ វាផ្ទៀងផ្ទាត់យ៉ាងតឹងរ៉ឹងវាលក្បាល ដែនប្រវែង និងដែនតម្លៃផ្លាស់ប្តូរទីតាំង។
- ផ្តល់ `PtrMphRef` សម្រាប់ខ្ច
- ការអនុវត្ត Rust ដែលមានសុវត្ថិភាពសុទ្ធ គ្មាន `unsafe` ទាំងអស់

## ឧទាហរណ៍ប្រើប្រាស់

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // សង់តារាងហាសឌីតក្នុងទម្រង់ល្អបំផុតតូចបំផុត ដោយផ្អែកលើសំណុំគន្លឹះខ្សែអក្សរថេរ។
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // ផ្ទៀងផ្ទាត់ថាគន្លឹះនីមួយៗផ្គូផ្គងតែមួយទៅនឹងស្លុតនៅក្នុង 0..len។
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // ប្រើ SIMD ដើម្បីលាយ និងស្វែងរកសូចនាជាបណ្តុំ។
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // សង់ទិដ្ឋភាពគ្មានការចម្លង ដោយផ្ទាល់ពីបៃដែលបានសេរីយ៉ាល់។
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ការពិពណ៌នាអំពីអ៊ីនធឺហ្វេស

- `PtrMph`៖ តារាងហាសឌីតក្នុងទម្រង់ល្អបំផុតតូចបំផុតដែលកាន់កាប់ទិន្នន័យផ្ទាល់ខ្លួន ផ្តល់ `from_hashes`、`from_keys`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty`、`bytes`、`bits_per_key`、`to_bytes`、`from_bytes`、`as_ref`
- `PtrMphRef`៖ ទិដ្ឋភាពអានតែ គ្មានការចម្លង ដែលផ្អែកលើបៃដែលបានសេរីយ៉ាល់ ឬ `PtrMph` ផ្តល់ `from_bytes`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty`
- `Error`៖ អង្គភាពកំហុសដែលត្រឡប់ នៅពេលការសង់ឬការបកស្រាយបរាជ័យ អនុវត្ត `Display` និង `core::error::Error`
