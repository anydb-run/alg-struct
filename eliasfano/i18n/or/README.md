# eliasfano

ମନୋଟୋନ୍‌ ଉଠୁନଥିବା `u64` ଅନୁକ୍ରମ ପାଇଁ ସଂକୁଚିତ Elias-Fano ଏନ୍‌କୋଡିଂ-ଡିକୋଡିଂ ଲାଇବ୍ରେରି, `no_std` ଓ ଜିରୋ-କପି ବୋରୋଇଂ ଭ୍ୟୁକୁ ସମର୍ଥନ କରେ, ଏବଂ [fearless_simd](https://crates.io/crates/fearless_simd) ମାଧ୍ୟମରେ ବ୍ୟାଚ୍‌ରେ ଉଚ୍ଚ-ନିମ୍ନ ବିଟ୍‌ ବିଭାଜନ ଓ ପୁନର୍ଗଠନକୁ ତ୍ୱରାନ୍ୱିତ କରେ।

SST ବ୍ଲକ୍ ଅଫସେଟ୍ ସୂଚୀ, ଇନ୍‌ଭର୍ଟେଡ୍ ଇନ୍‌ଡେକ୍ସ ଲିଷ୍ଟ ଇତ୍ୟାଦି ସ୍ଥାନ-ସମ୍ବେଦନଶୀଳ କ୍ରମବଦ୍ଧ ପୂର୍ଣ୍ଣାଙ୍କ ଅନୁକ୍ରମ ପରିଦର୍ଶନ ପାଇଁ ଉପଯୁକ୍ତ।

${ ./bench.md }

## ବୈଶିଷ୍ଟ୍ୟ

- ବିଟ୍‌-ସଂକୁଚିତ ନିମ୍ନ-ବିଟ୍‌ ଆରେ ଓ ଯୁନାରି ଏନ୍‌କୋଡିଂ ଉଚ୍ଚ-ବିଟ୍‌ ବିଟ୍‌ମ୍ୟାପ୍‌ର ସଂଯୁକ୍ତ ସଂରକ୍ଷଣ, ଯାହାର ସ୍ଥାନ ସୂଚନା-ତାତ୍ତ୍ୱିକ ନିମ୍ନସୀମାକୁ ନିକଟତର।
- ନିୟମିତ ସ୍ୟାମ୍ପଲିଂ `select1` ସୂଚୀ, ଯାହା ସ୍ଥିର-ସମୟ ଯାଦୃଚ୍ଛିକ ପଠନ ଓ ଦ୍ରୁତ ପରବର୍ତ୍ତୀ ଖୋଜକୁ ସମର୍ଥନ କରେ।
- ସିରିଆଲାଇଜେସନ୍‌ ଫର୍ମାଟ୍‌ରେ ମ୍ୟାଜିକ୍‌ ନମ୍ବର ଓ ସଂସ୍କରଣ ଯାଞ୍ଚ ରହିଛି; ଡିକୋଡିଂ ପର୍ଯ୍ୟାୟରେ ଦୈର୍ଘ୍ୟ, ପ୍ୟାଡିଂ ବିଟ୍‌, ସ୍ୟାମ୍ପଲିଂ ସୂଚୀ, ଓଭରଫ୍ଲୋ ସୀମା ଓ ମନୋଟୋନ୍‌ତାକୁ କଠୋର ଭାବରେ ଯାଞ୍ଚ କରାଯାଏ।
- `EliasFanoRef` ଦ୍ୱାରା ସିରିଆଲାଇଜ୍‌ କରାଯାଇଥିବା ବାଇଟ୍‌କୁ ସିଧାସଳଖ ବୋରୋ କରାଯାଏ, ଅତିରିକ୍ତ ମେମୋରି ଆବଣ୍ଟନ ଓ ଆଲାଇନ୍‌ମେଣ୍ଟ ଆବଶ୍ୟକତା ନାହିଁ।
- ପୂର୍ଣ୍ଣ-ସୁରକ୍ଷିତ Rust କାର୍ଯ୍ୟାନ୍ୱୟନ, କୌଣସି `unsafe` ନାହିଁ।

## ବ୍ୟବହାର ଦେଖାଇବା

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST ବ୍ଲକ୍‌ର ସ୍ଥାନ କିମ୍ବା ଇନ୍‌ଭର୍ଟେଡ୍ ଇନ୍‌ଡେକ୍ସ ଲିଷ୍ଟ ପରି ମନୋଟୋନ୍‌ ଉଠୁନଥିବା ଅଫସେଟ୍‌ ଅନୁକ୍ରମ ଗଠନ କରନ୍ତୁ।
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // ଯାଦୃଚ୍ଛିକ ପଠନ ଓ ପରବର୍ତ୍ତୀ ଖୋଜ।
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // ବ୍ୟାଚ୍‌ରେ ଯାଦୃଚ୍ଛିକ ପଠନ।
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ସିରିଆଲାଇଜ୍‌ କରାଯାଇଥିବା ବାଇଟ୍‌ରୁ ସିଧାସଳଖ ଜିରୋ-କପି ଭ୍ୟୁ ଗଠନ କରନ୍ତୁ।
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ଇଣ୍ଟରଫେସ୍‌ ବ୍ୟାଖ୍ୟା

- `EliasFano`: ଅଧସ୍ତନ ସଂରକ୍ଷଣ ଥିବା ଏନ୍‌କୋଡିଂ-ଡିକୋଡିଂ ଢାଞ୍ଚା, ଯାହା `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` ପ୍ରଦାନ କରେ।
- `EliasFanoRef`: ସିରିଆଲାଇଜ୍‌ କରାଯାଇଥିବା ବାଇଟ୍‌ କିମ୍ବା `EliasFano` ଉପରେ ଆଧାରିତ ଜିରୋ-କପି କେବଳ-ପଠନ ଭ୍ୟୁ, ଯାହା `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` ପ୍ରଦାନ କରେ।
- `Iter`: ସମସ୍ତ ସଂଖ୍ୟାକୁ କ୍ରମାନୁସାରେ ପରିଭ୍ରମଣ କରୁଥିବା ଇଟରେଟର, ଯାହା `Iterator` ଓ `ExactSizeIterator` କାର୍ଯ୍ୟାନ୍ୱୟନ କରେ।
- `Error`: ଏନ୍‌କୋଡିଂ ଓ ଯାଞ୍ଚ ବିଫଳ ହେଲେ ଫେରାଇଥିବା ତ୍ରୁଟି ଏନ୍‌ମ୍ୟୁ, ଯାହା `Display` ଓ `core::error::Error` କାର୍ଯ୍ୟାନ୍ୱୟନ କରେ।
