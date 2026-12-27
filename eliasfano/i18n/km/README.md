# eliasfano

បណ្ណាល័យកូដនិងដកកូដ Elias-Fano បង្រួម សម្រាប់លំដាប់ `u64` ម៉ូណូតូនមិនថយចុះ ដែលគាំទ្រ `no_std` និងទិដ្ឋភាពខ្ចីប្រើដោយគ្មានការចម្លង ព្រមទាំងប្រើ [fearless_simd](https://crates.io/crates/fearless_simd) ដើម្បីពន្លឿនការបំបែក និងស្តារឡើងវិញប៊ីតខ្ពស់ និងទាបជាក្រុម។

សមស្របសម្រាប់ស្ថានភាពដែលត្រូវការទំហំតិច ដែលមានលំដាប់ច្បួនគត់មានលំដាប់ ដូចជាសន្ទស្សន៍អូហ្វសេតប្លុក SST និងបញ្ជីបញ្ច្រាស។

${ ./bench.md }

## លក្ខណៈពិសេស

- រក្សាទុកជារួមគ្នាដោយអារេប៊ីតទាបបង្រួមតាមប៊ីត និងផែនទីប៊ីតខ្ពស់ប្រើកូដឯកតា ដែលទំហំជិតដល់ដែនកំណត់ទាបបំផុតតាមទ្រឹស្តីព័ត៌មាន
- យកគំរូសន្ទស្សន៍ `select1` ជាទៀងទាត់ ដើម្បីគាំទ្រការអានចៃដន្យក្នុងពេលថេរ និងការស្វែងរកតម្លៃបន្ទាប់យ៉ាងលឿន
- ទម្រង់ស៊េរីលក្ខណៈមានលេខស្គាល់ និងការផ្ទៀងផ្ទាត់កំណែ ហើយដំណាក់កាលដកកូដផ្ទៀងផ្ទាត់យ៉ាងតឹងរ៉ឹងនូវប្រវែង ប៊ីតបំពេញ សន្ទស្សន៍គំរូ ដែនលើស និងលក្ខណៈម៉ូណូតូន
- ផ្តល់ `EliasFanoRef` សម្រាប់ខ្ចីប៊ីតដែលបានស៊េរីលក្ខណៈដោយផ្ទាល់ ដោយមិនត្រូវការការកំណត់ទំហំអង្គចងចាំបន្ថែម ឬលក្ខខណ្ឌសមមាត្រ
- ការអនុវត្ត Rust សុវត្ថិភាពសុទ្ធ ដោយគ្មាន `unsafe` ទាំងស្រុង

## ឧទាហរណ៍ប្រើប្រាស់

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // ស្ថាបនាលំដាប់អូហ្វសេតម៉ូណូតូនមិនថយចុះ ដូចជាទីតាំងប្លុក SST ឬបញ្ជីបញ្ច្រាស។
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // អានចៃដន្យ និងស្វែងរកតម្លៃបន្ទាប់។
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // អានចៃដន្យជាក្រុម។
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ស្ថាបនាទិដ្ឋភាពគ្មានការចម្លងដោយផ្ទាល់ពីប៊ីតដែលបានស៊េរីលក្ខណៈ។
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ការពិពណ៌នាអំពីចំណុចចូល

- `EliasFano`៖ រចនាសម្ព័ន្ធកូដនិងដកកូដដែលកាន់ការផ្ទុកកម្រិតទាប ផ្តល់ `from_sorted`、`from_bytes`、`to_bytes`、`encode_to`、`as_ref`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`、`bytes`、`bits_per_entry`
- `EliasFanoRef`៖ ទិដ្ឋភាពអានតែមួយគត់ zero-copy ដោយផ្អែកលើបៃត៍ដែលបានធ្វើស៊េរីកម្ម ឬ `EliasFano` ដែលផ្តល់ `from_bytes`、`get`、`get_batch`、`next_geq`、`iter`、`len`、`is_empty`、`max_val`
- `Iter`៖ អ៊ីតេរ៉ាទ័រសម្រាប់ធ្វើដំណើរឆ្លងកាត់តម្លៃទាំងអស់តាមលំដាប់ ដែលអនុវត្ត `Iterator` និង `ExactSizeIterator`
- `Error`៖ អង្គចម្រុះកំហុសដែលត្រូវបានបង្តាស់នៅពេលការធ្វើកូដកម្ម និងការផ្ទៀងផ្ទាត់បរាជ័យ ដែលអនុវត្ត `Display` និង `core::error::Error`
