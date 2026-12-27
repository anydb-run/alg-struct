# ဘိုက်တီး ပရိုဆစ် အညွှန်းကိန်း

`PrefixIndex` သည် ဖတ်များရေးနည်း routing table နှင့် subscription table အတွက် immutable snapshot တည်ဆောက်ပေးသည်။ အနီးစပ်ဝင် branches များကို consecutive node interval ထဲတွင် ထားရှိပြီး၊ shared path ကို တစ်ကြိမ်တည်း မှတ်တမ်းတင်သည်။ Query သည် path တစ်လျှောက်တည်း match လုပ်ပြီး၊ memory မချွင်း၊ character encoding ပေါ်မမူတည်ပါ။

## အသုံးပြုနည်း

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` သည် prefix များကို နူမှကြာသောအထိ byte count နှင့် value reference များကို ပြန်လည်ပေးသည်။ Routing သည် invalidated entries များကို ချစ်ကွဲပြီးမှ နောက်ဆုံး item ကို ယှက်ယ့်သည်။ Subscription သည် matches အားလုံးကို မှတ်တမ်းတင်သည်။ Empty prefix သည် key ใดๆကိုမဆို match လုပ်ပြီး၊ duplicate prefix များအတွက် နောက်ဆုံး value ကို ယှက်ယ့်သဖြင့် prefix တစ်ခုတည်းအတွက် subscribers များသည် group ပြုလုပ်ရမည်။

တည်ဆောက်စဉ် byte အလိုက် stable sort လုပ်ပြီး common prefix အလိုက် group ပြုလုပ်သည်။ Query သည် single-branch node သို့မဟုတ် first byte အားလုံးကို cover ဖြစ်နေသော node ကို တွေ့ရသည့်အခါ တိုက်ရိုက် locate လုပ်ပြီး၊ အခြား node များအတွက် binary search သုံးပြီး full label ကို နှိုင်းယှဉ်သည်။ Branch count သည် single byte value range ဖြင့် ကန့်သတ်ခံရပြီး၊ ကြာချိန်သည် query key length နှင့် linear အဖြင့် တိုးသည်။ Update သည် snapshot ကို ပြန်တည်ဆောက်ရပြီး၊ switchover အစဉ် old/new index များနှင့် build buffer အတွက် memory ကို တစ်ပြိုင်နက် ထားရှိရမည်။
