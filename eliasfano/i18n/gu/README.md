# eliasfano

મોનોટોનિક રીતે બિન-ઘટતી `u64` શ્રેણીઓ માટેની સઘન Elias-Fano એન્કોડિંગ/ડિકોડિંગ લાઇબ્રેરી, જે `no_std` અને શૂન્ય-કોપી બોરોયિંગ વ્યૂઝને સપોર્ટ કરે છે અને [fearless_simd](https://crates.io/crates/fearless_simd) દ્વારા બેચમાં ઉચ્ચ-નિમ્ન બિટ્સના વિભાજન અને પુનઃસ્થાપનને ઝડપી બનાવે છે.

SST બ્લોક ઑફસેટ ઇન્ડેક્સ, ઇન્વર્ટેડ ઇન્ડેક્સ યાદીઓ જેવા સ્થાન-સંવેદનશીલ ક્રમબદ્ધ પૂર્ણાંક શ્રેણીના ઉપયોગક્રમો માટે યોગ્ય.

${ ./bench.md }

## સુવિધાઓ

- બિટ-સઘન નિમ્ન-બિટ્સ એરે અને યુનરી એન્કોડેડ ઉચ્ચ-બિટ્સ બિટમેપના સંયુક્ત સંગ્રહથી સ્થાન માહિતી-સૈદ્ધાંતિક નિમ્ન સીમાની નજીક રહે છે
- નિયમિત સેમ્પલિંગ ધરાવતા `select1` ઇન્ડેક્સને સપોર્ટ કરે છે, જેથી સ્થિર-સમય યાદૃચ્છિક વાંચન અને ઝડપી સક્સેસર ક્વેરી શક્ય બને છે
- સિરિયલાઇઝેશન ફોર્મેટમાં મેજિક નંબર અને વર્ઝન ચકાસણી સામેલ છે; ડિકોડિંગ દરમિયાન લંબાઈ, પેડિંગ બિટ્સ, સેમ્પલિંગ ઇન્ડેક્સ, ઓવરફ્લો સીમાઓ અને મોનોટોનિસિટીની કડક ચકાસણી થાય છે
- `EliasFanoRef` સિરિયલાઇઝ્ડ બાઇટ્સને સીધા બોરો કરવાની સુવિધા આપે છે, જેથી વધારાના મેમરી એલોકેશન અને એલાઇનમેન્ટની જરૂર પડતી નથી
- શુદ્ધ સલામત Rust અમલીકરણ, કોઈ `unsafe` નથી

## ઉપયોગનું દૃષ્ટાંત

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST બ્લોક સ્થાનો અથવા ઇન્વર્ટેડ ઇન્ડેક્સ યાદીઓ જેવી મોનોટોનિક રીતે બિન-ઘટતી ઑફસેટ શ્રેણી બનાવો.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // યાદૃચ્છિક વાંચન અને સક્સેસર ક્વેરી કરો.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // બેચમાં યાદૃચ્છિક વાંચન કરો.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // સિરિયલાઇઝ્ડ બાઇટ્સમાંથી સીધું શૂન્ય-કોપી વ્યૂ બનાવો.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ઇન્ટરફેસ વિવરણી

- `EliasFano`: નીચ્ચ સ્તરના સ્ટોરેજ ધરાવતો એન્કોડિંગ/ડિકોડિંગ સ્ટ્રક્ચર, જે `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` પૂરું પાડે છે
- `EliasFanoRef`: સિરિયલાઇઝ્ડ બાઇટસ અથવા `EliasFano` પર આધારિત ઝિરો-કોપી રીડ-ઓનલી વ્યુ, જે `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` પૂરું પાડે છે
- `Iter`: સંપૂર્ણ મૂલ્યોને ક્રમવાર ટ્રાવર્સ કરતો ઇટરેટર, જે `Iterator` અને `ExactSizeIterator` અપ્લિમેન્ટ કરે છે
- `Error`: એન્કોડિંગ અને ચકાસણી નિષ્ફળતા પર પરત થતો ઇરર ઈનમ, જે `Display` અને `core::error::Error` અપ્લિમેન્ટ કરે છે
