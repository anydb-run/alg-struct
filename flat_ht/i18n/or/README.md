# flat_ht

ଡାଟାବେସ୍ ହ୍ୟାଶ୍ ଜଏନ୍, ହ୍ୟାଶ୍ ଏଗ୍ରିଗେସନ୍ ଏବଂ ଡୁପ୍ଲିକେଟ୍-ନିବାରଣ ଅପରେଟର୍‌ଗୁଡ଼ିକ ପାଇଁ ଭେକ୍ଟର୍-ଖୋଜା ସକ୍ଷମ ଫ୍ଲାଟ୍ ହ୍ୟାଶ୍ ଟେବୁଲ୍ ଲାଇବ୍ରେରି, ସମ୍ପୂର୍ଣ୍ଣ ସୁରକ୍ଷିତ Rust କାର୍ଯ୍ୟାନ୍ୱୟନ ଏବଂ `no_std` ସମର୍ଥନ। [fearless_simd](https://crates.io/crates/fearless_simd) ମାଧ୍ୟମରେ ଏକଥରରେ 16ଟି କଣ୍ଟ୍ରୋଲ୍ ବାଇଟ୍‌କୁ ସମାନ୍ତରାଳ ଭାବେ ମେଳ କରାଯାଏ; 7-ବିଟ୍ ଫିଙ୍ଗରପ୍ରିଣ୍ଟ ଏବଂ 87.5% ସର୍ବାଧିକ ଲୋଡ୍ ଫ୍ୟାକ୍ଟର ସହ ମିଶ୍ରିତ ହୋଇ କ୍ୟାଶ୍ ହିଟ୍ ଘନତା ବଢ଼ାଏ।

## ବୈଶିଷ୍ଟ୍ୟ

- 16-ସ୍ଲଟ୍ ଭେକ୍ଟର୍ କଣ୍ଟ୍ରୋଲ୍ ଗ୍ରୁପ୍: `match_byte` ସମାନ୍ତରାଳ ଭାବେ କଣ୍ଟ୍ରୋଲ୍ ବାଇଟ୍ ଫିଲ୍ଟର୍ କରେ, ଏକ କ୍ୟାଶ୍ ଲାଇନ୍ ପଢ଼ିବାରେ ଅଧିକାଂଶ ଅବୈଧ ଖୋଜା ବାଦ୍ ଦିଆଯାଏ
- `FlatMultiMap`: ଅନ୍ତର୍ନିହିତ ଏମ୍ବେଡେଡ୍ ଲାଇନ୍-ଲିଙ୍କ୍ ଲିଷ୍ଟ ବିହନ, ବିଭିନ୍ନ ହ୍ୟାଶ୍ ସ୍ଲଟ୍ ଅନୁସାରେ ଲୋଡ୍ ଗଣନା, ପୁନରାବୃତ୍ତ କୀର ଟିଏଣ୍ଟିଂ ଅର୍ଥହୀନ ବିସ୍ତାର ଘଟାଏନାହିଁ, 32-ବିଟ୍ ଇଣ୍ଡେକ୍ସ ସୀମା ଅତିକ୍ରମରେ ସ୍ପଷ୍ଟ ତ୍ରୁଟି ଫେରାଏ
- `FlatGroupTable`: ହ୍ୟାଶ୍ ଏଗ୍ରିଗେସନ୍ ଏବଂ ଡୁପ୍ଲିକେଟ୍-ନିବାରଣ ପାଇଁ ସୁସଂଲଗ୍ନ ଘନ ଗ୍ରୁପ୍ ନମ୍ବର୍ ବଣ୍ଟନ, କୀ ଡାଟା ବାହ୍ୟ କଲମ୍-ଆଧାରିତ କିମ୍ବା ମେମୋରି-ପୁଲ୍ ବଫର୍‌ରେ ରହେ, କପି କରିବା ଆବଶ୍ୟକ ନାହିଁ
- ଶୂନ୍ୟ `unsafe` କାର୍ଯ୍ୟାନ୍ୱୟନ, `no_std` ସହ `alloc` ସମର୍ଥନ

## ବ୍ୟବହାର ପ୍ରଦର୍ଶନ

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // ହ୍ୟାଶ୍ ଜଏନ୍‌ର ନିର୍ମାଣ ପକ୍ଷ ପାଇଁ ବହୁ-ମୂଲ୍ୟ ମ୍ୟାପିଂ, ପୁନରାବୃତ୍ତ କୀ ଏବଂ ଖାଲି-ମୂଲ୍ୟ ଧାରଣକାରୀ ଲାଇନ୍ ସମର୍ଥନ।
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // ହ୍ୟାଶ୍ ଏଗ୍ରିଗେସନ୍ ଓ ଡୁପ୍ଲିକେଟ୍-ନିବାରଣ ପାଇଁ ସୁସଂଲଗ୍ନ ଗ୍ରୁପ୍-ନମ୍ବର୍ ଟେବୁଲ୍।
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

## ଇଣ୍ଟରଫେସ୍ ବ୍ୟାଖ୍ୟା

- `FlatMultiMap` ଏବଂ `ChainIter`: ବହୁ-ମୂଲ୍ୟ ଲାଇନ୍-ଲିଙ୍କ୍ ଲିଷ୍ଟ ହ୍ୟାଶ୍ ଟେବୁଲ୍ ଓ ଲିଙ୍କ୍-ଆଧାରିତ ଇଟରେଟର୍, `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` ପ୍ରଦାନ କରେ
- `FlatGroupTable`: ଘନ ଗ୍ରୁପ୍-ନମ୍ବର୍ ହ୍ୟାଶ୍ ଟେବୁଲ୍, `find`, `find_or_insert`, `clear` ପ୍ରଦାନ କରେ
- `match_byte`: 16-ବାଇଟ୍ କଣ୍ଟ୍ରୋଲ୍ ଗ୍ରୁପ୍ ଭେକ୍ଟର୍ ମେଳ ଫଙ୍କସନ୍
- `Error`: ଇଣ୍ଡେକ୍ସ ସୀମା ଅତିକ୍ରମ ତ୍ରୁଟି ଏନ୍‌ମ୍ୟୁମ୍
