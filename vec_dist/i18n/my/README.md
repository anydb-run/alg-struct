# vec_dist

ဗက်တာရှာဖွေမှုနှင့် ဒေတာဘေ့စ် အကွာအဝေး တွက်ချက်မှုများအတွက် ပလက်ဖောင်းစုံသုံး ဗက်တာပြောင်းလဲမှု အော်ပရေတာ လိုင်ဘရာရီတစ်ခုဖြစ်ပြီး၊ လုံခြုံမှုအပေါ်အလေးထားသည့် Rust ဖြင့် ရေးသားထားကာ `no_std` ကို ထောက်ပံ့သည်။ [fearless_simd](https://crates.io/crates/fearless_simd) ကို အသုံးပြု၍ floating-point နှင့် zero-copy little-endian byte slice အကွာအဝေး core function များကို အရှိန်မြှင့်ပေးပြီး၊ matrix မလိုအပ်သော လျင်မြန်သည့် Walsh-Hadamard Transform နှင့် 1-bit binary quantization estimator တို့ကိုလည်း ပံ့ပိုးပေးသည်။

## အဓိကလုပ်ဆောင်ချက်များ

- အကွာအဝေး core function များ: Manhattan distance၊ squared Euclidean distance၊ Euclidean distance၊ inner product၊ cosine distance နှင့် L2 norm တို့ကို အပြည့်အဝထောက်ပံ့ပြီး၊ little-endian byte slice များကို တိုက်ရိုက်ဖတ်ရှုနိုင်သော zero-copy ဗားရှင်းများလည်း ပါဝင်သည်
- Matrix မလိုအပ်သော orthogonal rotation: `fwht_in_place` သည် vectorized butterfly operation များကို အသုံးပြု၍ in-place နှင့် normalized လျင်မြန်သည့် Walsh-Hadamard Transform ကို ပြုလုပ်ပေးသည်
- 1-bit binary quantization: `BinaryQuantizer` နှင့် `BinaryCode` တို့သည် deterministic sign flipping နှင့် orthogonal rotation တို့ကို ပေါင်းစပ်၍ high-dimensional vector များကို compressed ပြုလုပ်ပေးပြီး၊ inner product နှင့် squared Euclidean distance တို့အတွက် unbiased estimation များကို ပံ့ပိုးပေးသည်
- `unsafe` မပါဘဲ ရေးသားထားပြီး `no_std` နှင့် `alloc` တို့ကို ထောက်ပံ့သည်

## အသုံးပြုပုံပြသချက်

```rust
use vec_dist::{BinaryQuantizer, cosine_f32, dot_f32, l2_sq_f32, l2_sq_f32_le};

fn main() {
  let a = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
  let b = [2.0f32, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 7.0];

  let l2_sq = l2_sq_f32(&a, &b).expect("l2_sq");
  let dot = dot_f32(&a, &b).expect("dot");
  let cos = cosine_f32(&a, &b).expect("cosine");

  let a_le: Vec<u8> = a.iter().flat_map(|v| v.to_le_bytes()).collect();
  let b_le: Vec<u8> = b.iter().flat_map(|v| v.to_le_bytes()).collect();
  let l2_sq_bytes = l2_sq_f32_le(&a_le, &b_le).expect("l2_sq_le");
  assert!((l2_sq - l2_sq_bytes).abs() < 1e-5);

  // Matrix မလိုအပ်သော orthogonal rotation အပေါ် အခြေခံထားသည့် 1-bit binary quantization estimation။
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## Interface ရှင်းလင်းချက်

- `l1_f32`၊ `l2_sq_f32`၊ `l2_f32`၊ `dot_f32`၊ `cosine_f32`၊ `l2_norm_f32`: slice vector အကွာအဝေး function များ
- `l1_f32_le`၊ `l2_sq_f32_le`၊ `dot_f32_le`၊ `cosine_f32_le`၊ `l2_norm_f32_le`: little-endian raw byte slice များအတွက် zero-copy အကွာအဝေး function များ
- `fwht_in_place`: in-place နှင့် normalized လျင်မြန်သည့် Walsh-Hadamard Transform
- `BinaryQuantizer` နှင့် `BinaryCode`: 1-bit quantization coding နှင့် estimation interface များ
- `Error`: dimension မကိုက်ညီခြင်း၊ byte length မမှန်ခြင်းနှင့် vector ဟာလွတ်ခြင်းဆိုင်ရာ error enum
