# eliasfano

တစ်လျှောက်တစ်လျှောက် မလျော့သော `u64` အစဉ်များအတွက် သိပ်သည်းသော Elias-Fano encode/decode လိုင်ဘရေရီဖြစ်ပြီး `no_std` နှင့် သုညကူးယူမှု borrow view များကို ထောက်ပံ့ကာ [fearless_simd](https://crates.io/crates/fearless_simd) မှတစ်ဆင့် batch high/low bit split နှင့် reassemble များကို အရှိန်မြှင့်ပေးသည်။

SST block offset index၊ inverted index စသည့် နေရာဧရိယာအပေါ် သတိထားရသော စီမံထားသည့် ကိန်းပြည့်အစဉ်များအတွက် သင့်လျော်သည်။

${ ./bench.md }

## လုပ်ဆောင်ချက်များ

- ဘစ်အရပ်သိပ်သည်းသော low bit array နှင့် unary encode high bit bitmap တို့ကို ပေါင်းစပ်သိမ်းဆည်းထားသဖြင့် နေရာဧရိယာသည် information-theoretic lower bound နှင့် နီးစပ်သည်
- `select1` index များကို ကာလပတ်မှတ်မှတ် sample လုပ်ထားသဖြင့် constant-time random access နှင့် လျင်မြန်သော successor query များကို ထောက်ပံ့သည်
- serialized format တွင် magic number နှင့် version check ပါဝင်ပြီး decode အဆင့်၌ length၊ padding bits၊ sample index များ၊ overflow bound များနှင့် တစ်လျှောက်တစ်လျှောက် မလျော့မှုတို့ကို တင်းကျပ်စွာ စစ်ဆေးသည်
- `EliasFanoRef` ဖြင့် serialized bytes များကို တိုက်ရိုက် borrow လုပ်နိုင်ပြီး အပို memory allocation သို့မဟုတ် alignment လိုအပ်ချက် မရှိ
- Rust safe implementation လုံးဝဖြစ်ပြီး `unsafe` မပါ

## အသုံးပြုပုံ နမူနာ

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST block position များ သို့မဟုတ် inverted index များကဲ့သို့ တစ်လျှောက်တစ်လျှောက် မလျော့သော offset အစဉ်တစ်ခုကို ဖန်တီးပါ။
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // Random access နှင့် successor query များ ပြုလုပ်ပါ။
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // Batch random access ပြုလုပ်ပါ။
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // Serialized bytes များမှတစ်ဆင့် သုညကူးယူမှု view များကို တိုက်ရိုက်ဖန်တီးပါ။
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## API ရှင်းလင်းချက်

- `EliasFano`：အောက်ခံ storage ကို ပိုင်ဆိုင်သော encode/decode structure ဖြစ်ပြီး `from_sorted`၊ `from_bytes`၊ `to_bytes`၊ `encode_to`၊ `as_ref`၊ `get`၊ `get_batch`၊ `next_geq`၊ `iter`၊ `len`၊ `is_empty`၊ `max_val`၊ `bytes`၊ `bits_per_entry` တို့ကို ပေးထားသည်
- `EliasFanoRef`：serialized bytes သို့မဟုတ် `EliasFano` အပေါ် အခြေခံသော သုညကူးယူမှု read-only view ဖြစ်ပြီး `from_bytes`၊ `get`၊ `get_batch`၊ `next_geq`၊ `iter`၊ `len`၊ `is_empty`၊ `max_val` တို့ကို ပေးထားသည်
- `Iter`：တန်ဖိုးအားလုံးကို အစဉ်လိုက် လှည့်ပတ်ဖတ်ရှုသော iterator ဖြစ်ပြီး `Iterator` နှင့် `ExactSizeIterator` တို့ကို implement လုပ်ထားသည်
- `Error`：encode နှင့် validation မအောင်မြင်သည့်အခါ ပြန်ပေးသော error enum ဖြစ်ပြီး `Display` နှင့် `core::error::Error` တို့ကို implement လုပ်ထားသည်
