# ptr_mph

ସ୍ଥିର ଅନନ୍ୟ କୀ ସେଟ୍ ପାଇଁ PtrHash ସର୍ବନିମ୍ନ ପରଫେକ୍ଟ ହ୍ୟାଶ୍ ଲାଇବ୍ରାରୀ, `no_std` ଏବଂ ଶୂନ୍ୟ-କପି ଋଣ-ଆଧାରିତ ଭ୍ୟୁକୁ ସମର୍ଥନ କରେ, [eliasfano](https://crates.io/crates/eliasfano) ଦ୍ୱାରା ଅତିରିକ୍ତ ପୁନଃମ୍ୟାପିଂ ସଂକୁଚିତ କରେ, [ihash](https://crates.io/crates/ihash) ମାଧ୍ୟମରେ ବାଇଟ୍-କୀ ହ୍ୟାଶ୍ ପ୍ରଦାନ କରେ, ଏବଂ [fearless_simd](https://crates.io/crates/fearless_simd) ସାହାଯ୍ୟରେ ବ୍ୟାଚ୍ ହ୍ୟାଶ୍ ମିଶ୍ରଣ ଓ ଗାଇଡ୍ ମୂଲ୍ୟ ଗଣନାକୁ ତ୍ୱରାନ୍ୱିତ କରେ।

ଡିକ୍ସନାରୀ ଇଣ୍ଡେକ୍ସ, ସ୍ଥିର ରାଉଟିଂ ଟେବୁଲ୍, କେବଳ-ପଢ଼ା କୀ-ଭ୍ୟାଲ୍ୟୁ ସ୍ନାପ୍‌ଶଟ୍ ଇତ୍ୟାଦି—କମ୍ ମେମୋରି ବ୍ୟବହାର ଏବଂ ସ୍ଥିର-ସମୟ ସ୍ଥାନନିର୍ଦ୍ଧାରଣ ଆବଶ୍ୟକ କରୁଥିବା ପରିଦୃଶ୍ୟ ପାଇଁ ଉପଯୁକ୍ତ।

${ ./bench.md }

## ବୈଶିଷ୍ଟ୍ୟ

- ନିର୍ଦ୍ଧାରିତ-ପ୍ରସ୍ଥ ଗାଇଡ୍ ମୂଲ୍ୟ ଏବଂ 60/30 ଢାଲଯୁକ୍ତ ବକେଟ୍ ରଣନୀତି ବ୍ୟବହାର କରେ; ବଡ଼ ବକେଟ୍‌ଗୁଡ଼ିକୁ ପ୍ରାଥମିକତାରେ ରଖି ସୀମିତ କୁକ୍କୁଟ୍ ବହିଷ୍କାର ସହିତ ସମନ୍ୱୟ କରେ
- ଅତିରିକ୍ତ ସ୍ଲଟ୍‌ଗୁଡ଼ିକୁ [eliasfano](https://crates.io/crates/eliasfano) ଦ୍ୱାରା ଏକଦିଗରେ ଅବୃଦ୍ଧ ଅନୁକ୍ରମ ଭାବେ ଏନ୍‌କୋଡ୍ କରାଯାଏ, ଶୂନ୍ୟ-କପି ଋଣ-ଆଧାରିତ ଅନୁରୋଧକୁ ସମର୍ଥନ କରେ
- ନିର୍ମାଣ ସମୟରେ ପୁନରାବୃତ୍ତ ହ୍ୟାଶ୍ ଚିହ୍ନଟ କରି ଇନ୍‌ପୁଟ୍‌କୁ ପ୍ରତ୍ୟାଖ୍ୟାନ କରେ, ନିରବ ସଂଘର୍ଷ ଏଡ଼ାଏ
- ସିରିଆଲାଇଜେସନ୍ ଫର୍ମାଟ୍‌ରେ ମ୍ୟାଜିକ୍ ନମ୍ବର ଏବଂ ସଂସ୍କରଣ ଯାଞ୍ଚ ରହିଛି; ଡିକୋଡିଂ ସମୟରେ ହେଡର୍ ଫିଲ୍ଡ, ଦୈର୍ଘ୍ୟ ସୀମା ଏବଂ ପୁନଃମ୍ୟାପ୍ ମୂଲ୍ୟର ପରିସରକୁ କଠୋର ଭାବେ ଯାଞ୍ଚ କରାଯାଏ
- `PtrMphRef` ମାଧ୍ୟମରେ ସିରିଆଲାଇଜ୍ କରାଯାଇଥିବା ବାଇଟ୍‌କୁ ସିଧାସଳଖ ଋଣରେ ନିଆଯାଇପାରେ; ଅତିରିକ୍ତ ମେମୋରି ଆବଣ୍ଟନ କିମ୍ବା ଆଲାଇନ୍‌ମେଣ୍ଟ ଆବଶ୍ୟକତା ନାହିଁ
- ପୂର୍ଣ୍ଣ ସୁରକ୍ଷିତ Rust କାର୍ଯ୍ୟାନ୍ୱୟନ, ଶୂନ୍ୟ `unsafe`

## ବ୍ୟବହାର ଉଦାହରଣ

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // ସ୍ଥିର ଷ୍ଟ୍ରିଙ୍ଗ୍ କୀ ସେଟ୍ ଆଧାରରେ ସର୍ବନିମ୍ନ ପରଫେକ୍ଟ ହ୍ୟାଶ୍ ଟେବୁଲ୍ ନିର୍ମାଣ କରନ୍ତୁ।
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // ପ୍ରତ୍ୟେକ କୀ 0..len ମଧ୍ୟରେ ଥିବା ସ୍ଲଟ୍‌କୁ ଅନନ୍ୟ ଭାବେ ମ୍ୟାପ୍ ହେଉଛି କି ନାହିଁ ଯାଞ୍ଚ କରନ୍ତୁ।
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ବ୍ୟବହାର କରି ବ୍ୟାଚ୍ ମିଶ୍ରଣ ଦ୍ୱାରା କ୍ୱେରି ଇଣ୍ଡେକ୍ସ ଗଣନା କରନ୍ତୁ।
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // ସିଧାସଳଖ ସିରିଆଲାଇଜ୍ କରାଯାଇଥିବା ବାଇଟ୍‌ରୁ ଶୂନ୍ୟ-କପି ଭ୍ୟୁ ତିଆରି କରନ୍ତୁ।
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ଇଣ

- `PtrMph`：ନିମ୍ନସ୍ତରୀୟ ଷ୍ଟୋରେଜ୍ ଧାରୀ ସର୍ବନିମ୍ନ ପରଫେକ୍ଟ ହ୍ୟାଶ୍ ଟେବୁଲ୍, ଯାହା `from_hashes`、`from_keys`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty`、`bytes`、`bits_per_key`、`to_bytes`、`from_bytes`、`as_ref` ପ୍ରଦାନ କରେ
- `PtrMphRef`：ସିରିଆଲାଇଜ୍‌କୃତ ବାଇଟ୍ କିମ୍ବା `PtrMph` ଉପରେ ଆଧାରିତ ଜିରୋ-କପି କେବଳ-ପଢ଼ିବା ଦୃଷ୍ଟି, ଯାହା `from_bytes`、`index_hash`、`index_key`、`index_batch`、`len`、`is_empty` ପ୍ରଦାନ କରେ
- `Error`：ନିର୍ମାଣ ଓ ଡିକୋଡିଂ ବିଫଳ ହେଲେ ଫେରାଉଥିବା ଏରର୍ ଏନମ୍, ଯାହା `Display` ଓ `core::error::Error` ଅବଲମ୍ବନ କରେ
