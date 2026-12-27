# vec_dist

ভেক্টৰ উন্মোচন আৰু ডাটাবেছ দূৰত্ব গণনাৰ বাবে ক্ৰছ-প্লেটফৰ্ম ভেক্টৰাইজড অপাৰেটৰ লাইব্ৰেৰী, সম্পূৰ্ণ সুৰক্ষিত Rust অৱলম্বন আৰু `no_std` সমৰ্থন। [fearless_simd](https://crates.io/crates/fearless_simd)ৰ সহায়ত floating-point আৰু zero-copy little-endian বাইট slice দূৰত্ব kernel ফাংচন ত্ৰিকোণ কৰা হয়, আৰু matrix-ফ্ৰী fast Walsh-Hadamard ট্ৰেন্সফৰ্ম আৰু এক-বিট বাইনাৰী কোৱান্টাইজেশ্ব এস্টিমেটৰ প্ৰদান কৰা হয়।

## বৈশিষ্ট্য

- দূৰত্ব kernel ফাংচন: Manhattan দূৰত্ব, squared Euclidean দূৰত্ব, Euclidean দূৰত্ব, dot product, cosine দূৰত্ব আৰু L2 নৰ্মৰ ব্যাপি, লগতে little-endian বাইট slice-ৰ পৰা প্ৰত্যক্ষ পাঠ কৰা zero-copy সংস্কৰণ
- Matrix-ফ্ৰী orthogonal rotation: `fwht_in_place`-এ ভেক্টৰাইজড butterfly কম্পিউটেচনেৰে in-place normalized fast Walsh-Hadamard ট্ৰেন্সফৰ্ম সম্পন্ন কৰে
- এক-বিট বাইনাৰী কোৱান্টাইজেশ্ব: `BinaryQuantizer` আৰু `BinaryCode`-এ deterministic sign flip আৰু orthogonal rotation-ৰে উচ্চ-মাত্ৰিক ভেক্টৰ সংকোচন কৰে, dot product আৰু squared Euclidean দূৰত্বৰ বাবে unbiased estimate প্ৰদান কৰে
- `unsafe` মুক্ত অৱলম্বন, `no_std` + `alloc` সমৰ্থন

## ব্যৱহাৰৰ দৃষ্টান্ত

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

  // matrix-ফ্ৰী orthogonal rotation-ৰ ভিত্তিত এক-বিট বাইনাৰী কোৱান্টাইজেশ্ব এস্টিমেট।
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## ইণ্টাৰফেছ বৰ্ণনা

- `l1_f32`、`l2_sq_f32`、`l2_f32`、`dot_f32`、`cosine_f32`、`l2_norm_f32`: slice ভেক্টৰ দূৰত্ব ফাংচন
- `l1_f32_le`、`l2_sq_f32_le`、`dot_f32_le`、`cosine_f32_le`、`l2_norm_f32_le`: little-endian raw বাইট slice zero-copy দূৰত্ব ফাংচন
- `fwht_in_place`: in-place normalized fast Walsh-Hadamard ট্ৰেন্সফৰ্ম
- `BinaryQuantizer` আৰু `BinaryCode`: এক-বিট কোৱান্টাইজেশ্ব encoding আৰু estimation ইণ্টাৰফেছ
- `Error`: মাত্ৰা mismatch, বাইট দৈৰ্ঘ্য অবৈধ, আৰু খালী ভেক্টৰৰ ত্ৰুটা enum
