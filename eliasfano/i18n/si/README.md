# eliasfano

මෝනෝටෝනික් (අඩු නොවන) `u64` අනුක්‍රම සඳහා සංයුක්ත Elias-Fano කෝඩර/ඩිකෝඩර පුස්තකාලයකි. `no_std` සහ ශූන්‍ය-පිටපත් ණය දෘෂ්ටිකෝණ සඳහා සහාය දක්වන අතර, [fearless_simd](https://crates.io/crates/fearless_simd) මඟින් සමූහික ඉහළ/පහළ බිටු වෙන් කිරීම හා ප්‍රතිස්ථාපනය වේගවත් කරයි.

SST බ්ලොක් ඔප්ට්සෙට් ඉන්ඩෙක්ස්, ඉන්වර්ටඩ් ලිස්ට් වැනි අවකාශ-සංවේදී පෙළගැස්වූ පූර්ණ සංඛ්‍යා අනුක්‍රම අවස්ථා සඳහා සුදුසුය.

${ ./bench.md }

## විශේෂාංග

- බිට්-පැකිස්ඩ් පහළ-බිට් අනුචිටා සහ යුනරි-කෝඩිං ඉහළ-බිට් බිට්මැප් එක්ව ගබඩා කරන අතර, අවකාශය තොරතුරු-සිද්ධාන්ත අවම සීමාවට ආසන්නය.
- නිතර නියැදිගත `select1` ඉන්ඩෙක්ස් මඟින් නියත-කාල අහඹු ප්‍රවේශය සහ වේගවත් පසුගාමී ප්‍රශ්න කිරීම් සඳහා සහාය දක්වයි.
- ප්‍රතික්‍රමීකරණ ආකෘතියේ මැජික් අංක සහ වේර්ෂන් පරීක්ෂා ඇතුළත් වන අතර, විකෝඩ් අදියරේ දිග, පැඩිං බිටු, නියැදි ඉන්ඩෙක්ස්, ඕවර්ෆ්ලෝ සීමා සහ මෝනෝටෝනික් බව දැඩිව පරීක්ෂා කරයි.
- `EliasFanoRef` මඟින් ප්‍රතික්‍රමීකරණ බයිට් කෙළින්ම ණයට ගත හැක; අමතර මතක වෙන් කිරීම හෝ පෙළගැස්වීමේ අවශ්‍යතා නොමැත.
- සම්පූර්ණයෙන්ම ආරක්ෂිත Rust ක්‍රියාන්විතයකි; `unsafe` කිසිවක් නොමැත.

## භාවිතා දර්ශනය

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // SST බ්ලොක් ඉස්ථාන හෝ ඉන්වර්ටඩ් ලිස්ට් වැනි අඩු නොවන ඔප්ට්සෙට් අනුක්‍රමයක් ගොඩනඟන්න.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // අහඹු ප්‍රවේශය සහ පසුගාමී ප්‍රශ්න කිරීම්.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // සමූහික අහඹු ප්‍රවේශය.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // ප්‍රතික්‍රමීකරණ බයිට්වලින් කෙළින්ම ශූන්‍ය-පිටපත් දෘෂ්ටිකෝණයක් ගොඩනඟන්න.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## API විස්තර

- `EliasFano`: යටිතල ගබඩාව අමාත්‍ය වන කෝඩර/ඩිකෝඩර ව්‍යුහයකි; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` සපයයි.
- `EliasFanoRef`: ප්‍රතික්‍රමීකරණ බයිට් හෝ `EliasFano` මත පදනම් වූ ශූන්‍ය-පිටපත් කියවීමට-පමණක් දෘෂ්ටිකෝණයකි; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` සපයයි.
- `Iter`: සියලු අගයන් පෙළගැස්වූ පරිදි ගමන් කරන ඉතරරයකි; `Iterator` සහ `ExactSizeIterator` ක්‍රියාත්මක කරයි.
- `Error`: කෝඩිං හෝ පරීක්ෂණ අසාර්ථක වූ විට ආපසු ලබා දෙන දෝෂ ගණයකි; `Display` සහ `core::error::Error` ක්‍රියාත්මක කරයි.
