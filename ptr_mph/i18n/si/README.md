# ptr_mph

ස්ථිතික වනිජ පූජක එකතුවක් සඳහා PtrHash ඉතා අවම පරිපූර්ණ හැෂිං ලයිබ්‍රරිය, `no_std` සහ සූන්‍ය-පිනිචරණ බෝරෝ දර්ශන සපයයි, [eliasfano](https://crates.io/crates/eliasfano) ඔවුරු ප්‍රතිසූදානනය සම්පීඩනය කිරීමට භාවිතා කරයි, [ihash](https://crates.io/crates/ihash) මගින් බයිට-පූජක හැෂිං සපයයි, සහ [fearless_simd](https://crates.io/crates/fearless_simd) ආශ්‍රයෙන් ඒකාබද්ධ හැෂ් මිශ්‍රණය සහ මාර්ගෝපදේශ අගය ගණනය වේගවත් කරයි.

වචනාවලි ඉන්දේක්සයන්, ස්ථිතික රූට් ඉන්දේක්සයන්, පූජක-අගය අර්ධානුක්‍රමික අවශේෂ වැනි අඩු යාවත්පිට්ටි භාවිතය සහ නියත කාල ස්ථානගත කිරීම අරමුණු කරන සිටුයෘණුන්ට යෙදුම්.

${ ./bench.md }

## විශේෂාංග

- නියත-පළල මාර්ගෝපදේශ අගයන් සහ 60/30 පක්ෂපාත බාක්කුව බෙදීමේ ප්‍රතිපතිය භාවිතා කරයි, විශාල බාක්කුවන් මුලින්ම තැන්පත් කිරීම සහ ඉඩකඩ-සීමිත බුගුරු ඉවත් කිරීම සමඟ.
- ඔවුරු ප්‍රමාණ [eliasfano](https://crates.io/crates/eliasfano) මගින් තනි-දිශා අඩු-නොවන අනුපිළිවෙලක් ලෙස කේතනය කරනු ලබයි, සූන්‍ය-පිනිචරණ බෝරෝ විමසාගැනීම් සහතික කිරීම.
- ඉදිකිරීමේ කාලයේ පුනරාවර්තන හැෂ් හඳුනාගෙන පැතිකම් ප්‍රතික්ෂේප කිරීම, නිශ්ශබ්ද ගැටුම් වැළැකීම.
- අනුක්‍රමික ක්‍රමාංගය මායා අංකය සහ අනුවාද පරීක්ෂාව අඩංගු වේ, විවේකනයේදී ශිරෂ ණීරුම, දිග සීමාවන් සහ ප්‍රතිසූදානනය අගය පරාසය ප්‍රබලව සත්‍යාපනය කරනු ලබයි.
- `PtrMphRef` අනුක්‍රමික බයිට සෘජුවම බෝරෝ කරයි, අමතර යාවත්පිට්ටි හුවමාරු හෝ සමානකරණ අවශ්‍යතාවන් නොමැත.
- ශුද්ධ පරිස්සම Rust අවකාශය, ශුන්‍ය `unsafe`.

## භාවිතා ප්‍රදර්ශනය

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // ස්ථිතික අකුරු-දාහැනුම් පූජක එකතුවක් පාදමින් ඉතා අවම පරිපූර්ණ හැෂ් ඉන්දේක්සයක් ගොඩනගයි.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // එක් එක් පූජකය 0..len තුළ ඇති ප්‍රමානයට තනිවම ප්‍රතිසූදානනය වන බව තහවුරු කරයි.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ඒකාබද්ධ මිශ්‍රණයෙන් විමසාගැනීම් ඉන්දේක්සයන් වේගවත් කරයි.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // අනුක්‍රමික බයිට සෘජුවම සූන්‍ය-පිනිචරණ දර්ශනයක් නිර්මාණය කරයි.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## අතුරුදොර විස්තර

- `PtrMph`：ඉඩපත් කරන ඉවසුන්-පහළ ගබඩාව සහිත ඉතා අවම පරිපූර්ණ හැෂ් ඉන්දේක්සය, `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` සපයයි.
- `PtrMphRef`：අනුක්‍රමික බයිට හෝ `PtrMph` පාදමින් සූන්‍ය-පිනිචරණ පූජක-මාත්‍ර දර්ශනය, `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` සපයයි.
- `Error`：ඉදිකිරීම හෝ විවේකනය අසාර්ථක වූ විට ආපසු ලැබෙන දෝෂ ඉන්දේක්සය, `Display` සහ `core::error::Error` ක්‍රියාත්මක කරයි.
