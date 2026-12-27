# vec_dist

વેક્ટર રિટ્રિવલ અને ડેટાબેઝ અંતર ગણતરી માટેની ક્રોસ-પ્લેટફોર્મ વેક્ટરાઇઝ્ડ ઓપરેટર લાઇબ્રેરી; સંપૂર્ણ સુરક્ષિત Rust અમલીકરણ, `no_std` સપોર્ટ. [fearless_simd](https://crates.io/crates/fearless_simd) ની મદદથી ફ્લોટિંગ-પોઇન્ટ અને ઝીરો-કોપી લિટલ-એન્ડિયન બાઇટ સ્લાઇસ અંતર કોર ફંક્શનો ઝડપી બનાવે છે, મેટ્રિક્સ-રહિત ઝડપી વૉલ્શ-અદામાડ ટ્રાન્સફોર્મ અને વન-બિટ બાઇનરી ક્વાન્ટાઇઝેશન એસ્ટિમેટર પૂરું પાડે છે.

## સુવિધાઓ

- અંતર કોર ફંક્શનો: મેનહેટન અંતર, સ્ક્વેર યુક્લિડિયન અંતર, યુક્લિડિયન અંતર, ડોટ પ્રોડક્ટ, કોસાઇન અંતર અને L2 નોર્મને આવરી લે છે, સાથે લિટલ-એન્ડિયન બાઇટ સ્લાઇસ સીધી વાંચતી ઝીરો-કોપી સંસ્કરણો પણ પૂરાં પાડે છે
- મેટ્રિક્સ-રહિત ઑર્થોગોનલ રોટેશન: `fwht_in_place` વેક્ટરાઇઝ્ડ બટરફ્લાય ઓપરેશનો દ્વારા ઇન-પ્લેસ નોર્મલાઇઝ્ડ ઝડપી વૉલ્શ-અદામાડ ટ્રાન્સફોર્મ પૂર્ણ કરે છે
- વન-બિટ બાઇનરી ક્વાન્ટાઇઝેશન: `BinaryQuantizer` અને `BinaryCode` નિશ્ચિત સાઇન ફ્લિપ અને ઑર્થોગોનલ રોટેશન મિલીને ઉચ્ચ-પરિમાણીય વેક્ટરો કમ્પ્રેસ કરે છે, ડોટ પ્રોડક્ટ અને સ્ક્વેર યુક્લિડિયન અંતર માટે અપક્ષેપી અંદાજ પૂરું પાડે છે
- શૂન્ય `unsafe` અમલીકરણ, `no_std` સાથે `alloc` સમર્થન

## ઉપયોગ પ્રદર્શન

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

  // મેટ્રિક્સ-રહિત ઓર્થોગોનલ પરિભ્રમણ પર આધારિત એક-બિટ બાઇનરી ક્વેન્ટાઇઝેશન અંદાજાકરણ.
  let quant = BinaryQuantizer::new(a.len(), 0x1234_5678).expect("quantizer");
  let code = quant.encode(&b).expect("encode");
  let rot_q = quant.rotate(&a).expect("rotate query");
  let est_dot = quant.estimate_dot_rotated(&rot_q, &code).expect("estimate");

  println!("l2_sq={l2_sq:.4} dot={dot:.4} est_dot={est_dot:.4} cos={cos:.6}");
}
```

## ઇન્ટરફેસ વર્ણન

- `l1_f32`, `l2_sq_f32`, `l2_f32`, `dot_f32`, `cosine_f32`, `l2_norm_f32`: સ્લાઇસ વેક્ટર અંતર ફંક્શન
- `l1_f32_le`, `l2_sq_f32_le`, `dot_f32_le`, `cosine_f32_le`, `l2_norm_f32_le`: લિટલ-એન્ડિયન રૂઢિગત બાઇટ સ્લાઇસ શૂન્ય-કોપી અંતર ફંક્શન
- `fwht_in_place`: સ્થળરહેત નોર્મલાઇઝ્ડ ફાસ્ટ વૉલશ-હડમાર્ડ ટ્રાન્સફોર્મ
- `BinaryQuantizer` અને `BinaryCode`: એક-બિટ ક્વેન્ટાઇઝેશન એન્કોડિંગ અને અંદાજ ઇન્ટરફેસ
- `Error`: આયામ અસંગતતા, અમાન્ય બાઇટ લંબાઈ અને ખાલી વેક્ટર ત્રુટિ એન્યુમરેશન
