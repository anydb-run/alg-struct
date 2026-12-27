# ptr_mph

સ્થિર અને અનન્ય કી સેટ માટેનું PtrHash મિનિમમ પરફેક્ટ હેશિંગ લાઇબ્રેરી, જે `no_std` અને શૂન્ય-કોપી બોરોયિંગ વ્યૂને સપોર્ટ કરે છે, [eliasfano](https://crates.io/crates/eliasfano) દ્વારા ઓવરફ્લો રીમેપિંગ કમ્પ્રેસ કરે છે, [ihash](https://crates.io/crates/ihash) દ્વારા બાઇટ કી હેશિંગ પૂરું પાડે છે, અને [fearless_simd](https://crates.io/crates/fearless_simd) દ્વારા બેચ હેશ મિક્સિંગ અને ગાઇડિંગ વેલ્યુ ગણતરીને ઝડપી બનાવે છે.

ડિક્શનરી ઇન્ડેક્સિંગ, સ્થિર રૂટિંગ ટેબલ, રીડ-ઓનલી કી-વેલ્યુ સ્નેપશોટ જેવા ઓછા મેમરી વપરાશ અને કોન્સ્ટન્ટ-ટાઇમ લોકેશનની જરૂરિયાત ધરાવતા સંદર્ભો માટે યોગ્ય.

${ ./bench.md }

## સુવિધાઓ

- ફિક્સ્ડ-વિડ્થ ગાઇડિંગ વેલ્યુ અને 60/30 સ્ક્યૂડ બકેટિંગ વ્યૂહરચનાનો ઉપયોગ કરે છે; મોટા બકેટને પ્રાથમિકતા આપીને મૂકે છે અને બાઉન્ડેડ કૂકૂઆ ઇવિક્શનથી સંયુક્ત છે
- ઓવરફ્લો સ્લોટ [eliasfano](https://crates.io/crates/eliasfano) દ્વારા મોનોટોનિક નોન-ડિક્રીઝિંગ સિક્વન્સ તરીકે એન્કોડ થાય છે અને શૂન્ય-કોપી બોરોયિંગ ક્વેરીને સપોર્ટ કરે છે
- બિલ્ડ સમયે ડુપ્લિકેટ હેશની ઓળખ કરીને ઇનપુટ નકારે છે, જેથી સિલેન્ટ કન્ફ્લિક્ટ ટાળે છે
- સીરિયલાઇઝેશન ફોર્મેટમાં મેજિક નંબર અને વર્ઝન વેરિફિકેશન સામેલ છે; ડિકોડિંગ તબક્કે હેડર ફીલ્ડ, લંબાઈની સીમા અને રીમેપિંગ વેલ્યુ રેન્જની કડક ચકાસણી કરે છે
- `PtrMphRef` દ્વારા સીરિયલાઇઝ્ડ બાઇટને સીધા બોરો કરી શકાય છે, જેના માટે વધારાની મેમરી એલોકેશન અથવા એલાઇનમેન્ટની જરૂર પડતી નથી
- શુદ્ધ સેફ Rust અમલીકરણ, શૂન્ય `unsafe`

## ઉપયોગનું દૃષ્ટાંત

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // સ્થિર સ્ટ્રિંગ કી સેટના આધારે મિનિમમ પરફેક્ટ હેશ ટેબલ બનાવો.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // દરેક કી 0..len અંતર્ગતના સ્લોટ પર અનન્ય રીતે મેપ થાય છે તે ચકાસો.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMDનો ઉપયોગ કરીને ક્વેરી ઇન્ડેક્સને બેચમાં મિક્સ કરો.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // સીધા સીરિયલાઇઝ્ડ બાઇટમાંથી શૂન્ય-કોપી વ્યૂ બનાવો.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ઇન્ટરફેસ વિવરણી

- `PtrMph`: અંડરલાઇંગ સ્ટોરેજ ધરાવતું મિનિમમ પરફેક્ટ હેશ ટેબલ, જે `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` અને `as_ref` પૂરાં પાડે છે
- `PtrMphRef`: સીરિયલાઇઝ્ડ બાઇટ અથવા `PtrMph` પર આધારિત શૂન્ય-કોપી રીડ-ઓનલી વ્યૂ, જે `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` અને `is_empty` પૂરાં પાડે છે
- `Error`: બિલ્ડ અને ડિકોડિંગમાં નિષ્ફળતા સમયે પાછા મોકલાતી એરર એન્યુમરેશન, જે `Display` અને `core::error::Error` અમલીકૃત કરે છે
