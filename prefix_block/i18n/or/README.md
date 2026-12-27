# prefix_block

ନିର୍ଦ୍ଧାରିତ ପୁନରାରମ୍ଭ ବିନ୍ଦୁ ପ୍ରିଫିକ୍ସ-ଇନ୍କ୍ରିମେଣ୍ଟାଲ୍ କ୍ରମବଦ୍ଧ ବ୍ଲକ୍ ଏନ୍କୋଡିଂ-ଡିକୋଡିଂ ଲାଇବ୍ରାରୀ, ଯାହା `no_std` ଏବଂ ଜିରୋ-କପି ବୋରୋଡ୍ ଭ୍ୟୁକୁ ସମର୍ଥନ କରେ।

[eliasfano](https://crates.io/crates/eliasfano) ବ୍ୟବହାରରେ ପୁନରାରମ୍ଭ ବିନ୍ଦୁର ବାଇଟ୍ ଅଫସେଟ୍‌କୁ ସଂକୁଚିତ ଭାବରେ ଇଣ୍ଡେକ୍ସ କରେ, ଏବଂ [fearless_simd](https://crates.io/crates/fearless_simd) ବ୍ୟବହାରରେ ପାଶ୍ୱର୍ତ୍ତୀ କୀଗୁଡ଼ିକର ସାଧାରଣ ପ୍ରିଫିକ୍ସ ଦୈର୍ଘ୍ୟକୁ ଭେକ୍ଟରାଇଜ୍ କରି ଗଣନା କରେ; ଏହା SST ଡାଟା ବ୍ଲକ୍ ଏବଂ କମ୍ପାକ୍ଟ ଅବଜେକ୍ଟ ମେଟାଡାଟା ବ୍ଲକ୍ ପାଇଁ ଉପଯୁକ୍ତ।

${ ./bench.md }

## ବୈଶିଷ୍ଟ୍ୟ

- ଲେଖାଯାଉଥିବା କୀଗୁଡ଼ିକୁ ବାଇଟ୍ କ୍ରମ ଅନୁସାରେ କଠୋର ଭାବେ କ୍ରମବର୍ଦ୍ଧମାନ ରଖିବା ଆବଶ୍ୟକ; ପୁନରାବୃତ୍ତି କିମ୍ବା ଅକ୍ରମିତ କୀକୁ ଅସ୍ୱୀକାର କରେ
- ପୁନରାରମ୍ଭ ବ୍ୟବଧାନ ଅନୁସାରେ ସମ୍ପୂର୍ଣ୍ଣ କୀ ଏବଂ ପ୍ରିଫିକ୍ସ-ଇନ୍କ୍ରିମେଣ୍ଟାଲ୍ ସଫିକ୍ସ ସଂରକ୍ଷଣ କରେ; ଭେରିଏବଲ୍-ଲେଙ୍ଥ ପୂର୍ଣ୍ଣାଙ୍କ ଏନ୍କୋଡିଂ ସହିତ ଏହା ପୁନରାବୃତ୍ତି ପ୍ରିଫିକ୍ସର ଓଭରହେଡ୍ କମାଏ
- Elias-Fano ଏନ୍କୋଡିଂ ବ୍ୟବହାରରେ ପୁନରାରମ୍ଭ ବିନ୍ଦୁର ବାଇଟ୍ ଅଫସେଟ୍ ଏନ୍କୋଡ୍ କରେ; ଡିକୋଡିଂ ପକ୍ଷ ଜିରୋ-କପି ଭ୍ୟୁ ମାଧ୍ୟମରେ ବାଇନାରି ସନ୍ଧାନରେ ସ୍ଥାନ ନିର୍ଦ୍ଧାରଣ କରେ
- ଶେଷ ଭାଗରେ ମ୍ୟାଜିକ୍ ନମ୍ବର, ଭର୍ସନ, ରିଜର୍ଭ୍ ଫ୍ଲାଗ୍ ଏବଂ ଦୈର୍ଘ୍ୟ ଯାଞ୍ଚ ରହିଛି; କାଟିଯାଇଥିବା, କ୍ଷତିଗ୍ରସ୍ତ କିମ୍ବା ଅବୈଧ ଲେଆଉଟ୍ ଇନ୍‌ପୁଟ୍ ପାଇଁ କ୍ରାଶ୍ ଘଟାଇବା ପରିବର୍ତ୍ତେ ତ୍ରୁଟି ଫେରାଏ
- `get` ହିପ୍ ଆଲୋକେସନ୍ ବିନା ସନ୍ଧାନ କରି ବୋରୋଡ୍ ଭ୍ୟୁ ସ୍ଲାଇସ୍ ଫେରାଏ, ଏବଂ କ୍ରମିକ ଓ ଓଲଟା ଟ୍ରାଭର୍ସାଲ୍ ପାଇଁ ଦ୍ୱିମୁଖୀ କର୍ସର୍ ସମର୍ଥନ ଦେଏ
- ପୂର୍ଣ୍ଣ ସୁରକ୍ଷିତ Rust କାର୍ଯ୍ୟାନ୍ୱୟନ, କୌଣସି `unsafe` ନାହିଁ

## ବ୍ୟବହାର ଉଦାହରଣ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // ବାଇଟ୍ କ୍ରମ ଅନୁସାରେ କଠୋର ଭାବେ କ୍ରମବର୍ଦ୍ଧମାନ ମଲ୍ଟି-ଟେନାଣ୍ଟ ଅବଜେକ୍ଟ କୀ ଲେଖନ୍ତୁ।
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

  // ଜିରୋ-କପି ଯାଞ୍ଚ କରି ପଏଣ୍ଟ୍ ଲୁକଅପ୍ କାର୍ଯ୍ୟ କରନ୍ତୁ।
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // ଲକ୍ଷ୍ୟଠାରୁ ବଡ଼ କିମ୍ବା ସମାନ ପ୍ରଥମ କୀକୁ ଖୋଜି ପରେକୁ ଟ୍ରାଭର୍ସ କରନ୍ତୁ।
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ଇଣ୍ଟରଫେସ୍ ବିବରଣୀ

- `DEFAULT_RESTART_INTERVAL`: ଡିଫଲ୍ଟ ପୁନରାରମ୍ଭ ବିନ୍ଦୁ ବ୍ୟବଧାନ ସ୍ଥିରାଙ୍କ
- `BlockBuilder`: ବ୍ଲକ୍ ବିଲ୍ଡର୍, `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` ପ୍ରଦାନ କରେ
- `BlockRef`: ସିରିଆଲାଇଜ୍ କରାଯାଇଥିବା ବାଇଟ୍ ଉପରେ ଆଧାରିତ ଜିରୋ-କପି କେବଳ-ପଢ଼ା ଭ୍ୟୁ, `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` ପ୍ରଦାନ କରେ
- `Cursor`: ଦ୍ୱିମୁଖୀ କର୍ସର୍, `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` ପ୍ରଦାନ କରେ
- `common_prefix_len`: ଭେକ୍ଟର୍ ନିର୍ଦ୍ଦେଶ ଆଧାରରେ ଦୁଇଟି ବାଇଟ୍ ସ୍ଲାଇସ୍‌ର ସର୍ବାଧିକ ସାଧାରଣ ପ୍ରିଫିକ୍ସ ଦୈର୍ଘ୍ୟ ଗଣନା କରେ
- `Error`: ନିର୍ମାଣ ଓ ଯାଞ୍ଚ ବିଫଳ ହେଲେ ଫେରାଯାଉଥିବା ତ୍ରୁଟି ଏନମ୍, ଯାହା `Display` ଏବଂ `core::error::Error` କାର୍ଯ୍ୟାନ୍ୱୟନ କରେ
