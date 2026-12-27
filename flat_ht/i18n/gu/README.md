# flat_ht

ડેટાબેઝ હેશ જોઇન, હેશ એગ્રિગેશન અને ડ્યુપ્લિકેટ-રિમૂવલ ઓપરેટરો માટે વેક્ટર-પ્રોબિંગ ફ્લેટ હેશ ટેબલ લાઇબ્રેરી, સંપૂર્ણ સુરક્ષિત Rust અમલીકરણ અને `no_std` સમર્થન. [fearless_simd](https://crates.io/crates/fearless_simd) ની મદદથી એક પાસમાં 16 કંટ્રોલ બાઇટ્સનું સમાંતર મેચિંગ કરીને, 7-બિટ ફિંગરપ્રિન્ટ અને 87.5% મહત્તમ લોડ ફેક્ટર સાથે કૅશ હિટ ઘનતા વધારે છે.

## સુવિધાઓ

- 16-સ્લોટ વેક્ટર કંટ્રોલ ગ્રુપ: `match_byte` કંટ્રોલ બાઇટ્સનું સમાંતર ફિલ્ટરિંગ કરે છે, એક જ કૅશ લાઇન વાંચીને મોટાભાગના અમાન્ય પ્રોબને બાકાત રાખી શકાય છે
- `FlatMultiMap`: અંતર્નિર્મિત એમ્બેડેડ રો-લિંક્ડ લિસ્ટ, વિવિધ હેશ સ્લોટ મુજબ લોડની ગણતરી કરે છે, પુનરાવર્તિત કીના ઝુકાવે અર્થહીન વિસ્તરણ ઉભું કરતું નથી, 32-બિટ ઇન્ડેક્સ મર્યાદા પાર થાય તો સ્પષ્ટ ત્રુટિ પાછી આપે છે
- `FlatGroupTable`: હેશ એગ્રિગેશન અને ડ્યુપ્લિકેટ-રિમૂવલ માટે સતત ઘન ગ્રુપ નંબરો ફાળવે છે, કી ડેટા બહારના કૉલમ-ઓરિએન્ટેડ અથવા મેમરી-પૂલ બફરમાં રહે છે, કોપી કરવાની જરૂર નથી
- શૂન્ય `unsafe` અમલીકરણ, `no_std` અને `alloc` સમર્થન

## ઉપયોગનું દૃષ્ટાંત

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // હેશ જોઇન બિલ્ડ સાઇડ મલ્ટિવેલ્યુ મેપિંગ, પુનરાવર્તિત કી અને નલ રો સમર્થિત.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // હેશ એગ્રિગેશન અને ડ્યુપ્લિકેટ-રિમૂવલ સતત ગ્રુપ-નંબર ટેબલ.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## ઇન્ટરફેસ વિવરણી

- `FlatMultiMap` અને `ChainIter`: મલ્ટિવેલ્યુ રો-લિંક્ડ લિસ્ટ હેશ ટેબલ અને ચેઇન ઇટરેટર; `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release` પૂરા પાડે છે
- `FlatGroupTable`: ઘન ગ્રુપ-નંબર હેશ ટેબલ; `find`, `find_or_insert`, `clear` પૂરા પાડે છે
- `match_byte`: 16-બાઇટ કંટ્રોલ ગ્રુપ વેક્ટર મેચિંગ ફંક્શન
- `Error`: ઇન્ડેક્સ મર્યાદા-પાર ત્રુટિ એન્યુમ
