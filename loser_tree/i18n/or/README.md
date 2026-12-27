# loser_tree

ଷ୍ଟୋରେଜ୍ ଇଞ୍ଜିନ୍ ମେର୍ଜ୍ କମ୍ପ୍ରେସନ୍ ଏବଂ ଡାଟାବେସ୍ ଏକ୍ସଟର୍ଣାଲ୍ ସର୍ଟିଂ ପାଇଁ ଫ୍ଲାଟ୍ ଆରେ ଲୋଜର ଟ୍ରୀ ଲାଇବ୍ରେରୀ; ସମ୍ପୂର୍ଣ୍ଣ ସୁରକ୍ଷିତ Rust ଅବହାରଣ, `no_std` ସହୟତା, ଶୂନ ବାହ୍ୟ ନିର୍ଭରତା।

ପାରମ୍ପରିକ ବାଇନେରି ହିପ୍ ପ୍ରତ୍ୟେକ ଡିକ୍ୟୁ ପାଇଁ ଅଧିକତମ ୨×log କେ ତୁଳନା ଆବଶ୍ୟକ କରେ; ଲୋଜର ଟ୍ରୀ ପ୍ରତି ଚାକିରିରେ ତୁଳନା ସଂଖ୍ୟାକୁ `ceil(log2(k))` ପର୍ଯ୍ୟନ୍ତ ସଙ୍କୁଚିତ କରେ, ଏବଂ କୀ ସମାନତାରେ ସ୍ଟ୍ରୀମ୍ ନମ୍ବରର ବର୍ଦ୍ଧମାନ କ୍ରମରେ ସ୍ଥାୟୀ ନିର୍ଣ୍ଣୟ କରେ, ଯାହା ପ୍ରକୃତିକ ଭାବରେ LSM ସ୍ତରୀୟ ଅଗ୍ରାଧିକାର ଏବଂ SQL ସ୍ଥାୟୀ ମେର୍ଜ୍ ସହ ସମ୍ମିଳିତ।

## ବୈଶିଷ୍ଟ୍ୟ

- ଫ୍ଲାଟ୍ କ୍ରମିକ ଆରେ ଲେଆଉଟ୍: କେବଳ ଗୋଟିଏ ଶକ୍ତି-ଆକାରର ଲୋଜର ଇଣ୍ଡେକ୍ସ ଆରେ ରକ୍ଷଣାବେକ୍ଷଣ, ଉତ୍କୃଷ୍ଟ କାଶ୍ locality
- ସ୍ଥାୟୀ ନିର୍ଣ୍ଣୟ ସାର୍ଥକତା: ସମାନ କୀ ପରିଦ୍ଦଶ୍ଟରେ ସର୍ବଦା କମ୍ ନମ୍ବରର ଇନପୁଟ୍ ଷ୍ଟ୍ରୀମ୍ ପ୍ରଥମେ ନିର୍ଗତ
- ଶୂନ ଅତିରିକ୍ତ କପି ପ୍ରତିସ୍ଥାପନ: `replace_winner` ଏକଥର ରିପ୍ଲେରେ ଡିକ୍ୟୁ ଏବଂ ପୂରଣ ଉଭୟ ସମ୍ପୂର୍ଣ୍ଣ କରେ
- ଶୂନ `unsafe` ଏବଂ ଶୂନ ନିର୍ଭରତା, `no_std` + `alloc` ସହୟତା

## ବ୍ୟବହାର ଦର୍ଶନ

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

## ଆପି ବିବରଣୀ

- `LoserTree::with_ord`: `Ord` ଆଧାରରେ ମିନ୍-ଟ୍ରୀ ଲୋଜର ଟ୍ରୀ ସଂରଚନା
- `LoserTree::new`: କଷ୍ଟମ୍ ତୁଳନା ଫଳନ ଆଧାରରେ ଲୋଜର ଟ୍ରୀ ସଂରଚନା
- `peek_winner`, `replace_winner`, `pop_winner`: ବର୍ତ୍ତମାନ ବିଜୟୀ ଦେଖା, ପ୍ରତିସ୍ଥାପନ ଏବଂ ପପ୍
- `stream_len`, `is_empty`: ଇନପୁଟ୍ ଷ୍ଟ୍ରୀମ୍ ସଂଖ୍ୟା ଏବଂ ଅନ୍ତିକ୍ଷିପ୍ତ ଅବସ୍ଥା ପଚାରଣ
