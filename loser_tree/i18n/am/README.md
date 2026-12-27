# loser_tree

ለስቶሬጅ ኢንጂን ማዋሃድና ማጭበርበር፣ ለዳታቤዝ ውጫዊ ማደራደር የተዘጋጀ፣ በተዘረጋ አረፋ የሚሠራ የተሸነፈዎች ዛፍ ላይብረሪ፤ ሙሉ በሙሉ ደህንነት ያለው የRust እገዳ ሲሆን `no_std`ን ይደግፋል፣ ዜሮ ውጫዊ ጥገኖች አሉት።

ከባህላዊ የሁለትዮሽ ማከማቻ እያንዳንዱ ከማከማቻው ሲወጣ እስከ ሁለት እጥፍ የሎጋሪዝም ደረጃ ማነጻጸር ሲያስፈልግ፣ የተሸነፈዎች ዛፍ በእያንዳንዱ እርምጃ የሚደረገውን ማነጻጸር ወደ `ceil(log2(k))` ይቀንሳል፤ ቁልፎቹ እኩል ሲሆኑም በፍሰት ቁጥር ዝርዝር ቅደም ተከት በተረጋጋ ሁኔታ ወሳኝ ውጤት ይሰጣል። ይህም በተፈጥሮው ከLSM ደረጃ ቅድሚያና ከSQL ተረጋጋ ማዋሃድ ጋር ይስማማል።

## ባህሪያት

- ተዘረጋና ቀጣይ የአረፋ አደራደር፦ የሚያስፈልገው የተሸነፈዎች መለያ አረፋ በሀይል መጠን የሚወሰን አንድ ብቻ ሲሆን፣ የካሽ ልጥፍነቱ በጣም ጥሩ ነው
- ተረጋጋ የውጤት ወሳኝነት፦ ቁልፎች እኩል በሆኑ ሁኔታዎች ሁሌ ቁጥሩ የበለ�
- ከተጨማሪ ኮፒ ያለ ቅያሪ፦ `replace_winner` በአንድ ጉዞ ውስጥ ከቅደም ተከተል ማውጣትንና ቦታን ማሟላትን ያጠናቅቃል
- ዜሮ `unsafe` እና ዜሮ ጥገኝነት፣ `no_std` በ `alloc` ጋር ይደግፋል

## የአጠቃቀም ምሳሌ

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

## የገጽ ማብራሪያ

- `LoserTree::with_ord`፦ በ`Ord` ላይ በመመሥረት የትንሹን የሚያሳይ የተሸናፊ ዛፍ ይገነባል
- `LoserTree::new`፦ በተሻጮ የማነጻጸር ፈንክሽን ላይ በመመሥረት የተሸናፊ ዛፍ ይገነባል
- `peek_winner`፣ `replace_winner`፣ `pop_winner`፦ የአሁኑን አሸናፊ መመልከት፣ መቀየር እና ማውጣት
- `stream_len`፣ `is_empty`፦ የግብዓት ፍሰት ብዛት እና የጠፋ ሁኔታ ማጥያቀፍ
