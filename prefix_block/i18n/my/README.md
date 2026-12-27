# prefix_block

ပုံသေ restart point prefix-increment ordered block codec library ဖြစ်ပြီး `no_std` နှင့် zero-copy borrowed view များကို ပံ့ပိုးသည်။

[eliasfano](https://crates.io/crates/eliasfano) ကို အသုံးပြု၍ restart point byte offset များကို ကျဉ်းမြောင်းစွာ index လုပ်ပြီး [fearless_simd](https://crates.io/crates/fearless_simd) ဖြင့် အနီးနား key များ၏ shared prefix length ကို vectorized တွက်ချက်သည်။ SST data block များနှင့် compact object metadata block များအတွက် သင့်လျော်သည်။

${ ./bench.md }

## လက္ခဏာများ

- ရေးသွင်းသော key များကို byte order အတိုင်း တိုးလာစေရန် တင်းကျပ်စွာ သတ်မှတ်ပြီး ထပ်တလဲလဲ သို့မဟုတ် အစဉ်မမှန် key များကို ငြင်းပယ်သည်။
- Restart interval အလိုက် full key နှင့် prefix increment suffix များကို သိမ်းဆည်းပြီး variable-length integer encoding နှင့် ပေါင်းစပ်ကာ ထပ်တလဲလဲ prefix များ၏ overhead ကို လျှော့ချပေးသည်။
- Elias-Fano encoding ဖြင့် restart point byte offset များကို encode လုပ်ပြီး decode လုပ်သည့်ဘက်တွင် zero-copy view ဖြင့် binary search ဖြင့် နေရာရှာဖွေသည်။
- အဆုံးတွင် magic number၊ version၊ reserved flag နှင့် length verification ပါဝင်သဖြင့် truncated၊ corrupted သို့မဟုတ် invalid layout input များအတွက် crash ဖြစ်စေခြင်းမရှိဘဲ error ပြန်ပေးသည်။
- `get` သည် heap allocation မရှိဘဲ ရှာဖွေကာ borrowed value slice ကို ပြန်ပေးပြီး bidirectional cursor ဖြင့် forward နှင့် reverse traversal နှစ်မျိုးစလုံးကို ပံ့ပိုးသည်။
- အပြည့်အဝ safe Rust implementation ဖြစ်ပြီး `unsafe` သုံးထားခြင်းမရှိပါ။

## အသုံးပြုပုံပြသချက်

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // Byte order အတိုင်း တင်းကျပ်စွာ တိုးလာသော multi-tenant object key များကို ရေးသွင်းပါ။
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

  // Zero-copy ဖြင့် verify လုပ်ပြီး point query ကို လုပ်ဆောင်ပါ။
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // Target ထက် ကြီး သို့မဟုတ် ညီမျှသော ပထမဆုံး key ကို ရှာဖွေပြီး နောက်ဘက်သို့ iterate လုပ်ပါ။
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## Interface ရှင်းလင်းချက်

- `DEFAULT_RESTART_INTERVAL`：ပုံမှန် restart point interval constant
- `BlockBuilder`：block builder ဖြစ်ပြီး `new`၊ `with_restart_interval`၊ `push`၊ `len`၊ `is_empty`၊ `finish` နှင့် `finish_into` တို့ကို ပံ့ပိုးသည်။
- `BlockRef`：serialized byte များအပေါ် အခြေခံထားသော zero-copy read-only view ဖြစ်ပြီး `from_bytes`၊ `len`၊ `is_empty`၊ `restart_interval`၊ `get`၊ `seek` နှင့် `iter` တို့ကို ပံ့ပိုးသည်။
- `Cursor`：bidirectional cursor ဖြစ်ပြီး `valid`၊ `key`၊ `val`၊ `advance`၊ `prev`၊ `seek_to_first` နှင့် `seek_to_last` တို့ကို ပံ့ပိုးသည်။
- `common_prefix_len`：SIMD instruction များအပေါ် အခြေခံ၍ byte slice နှစ်ခု၏ အရှည်ဆုံး shared prefix length ကို တွက်ချက်သည်။
- `Error`：build နှင့် validation မအောင်မြင်သောအခါ ပြန်ပေးသည့် error enum ဖြစ်ပြီး `Display` နှင့် `core::error::Error` တို့ကို implement လုပ်ထားသည်။
