# eliasfano

ഏകദിശകേന്ദ്രീകൃത അനിരവധിക്കുന്ന `u64` ശ്രേണികൾക്കുള്ള സാന്ദ്രതയുള്ള Elias-Fano കോഡിംഗ്/ഡീകോഡിംഗ് ലൈബ്രറി, `no_std` ഉം ഹെരി-കോപ്പി ബോറോഡ് വ്യൂകളും പിന്തുണയ്ക്കുന്നു, [fearless_simd](https://crates.io/crates/fearless_simd) വഴി ബാച്ച് ഹൈ/ലോ ബിറ്റ് വിഭജനവും പുനഃനിർമ്മാണവും ത്വരിതപ്പെടുത്തുന്നു.

SST ബ്ലോക്ക് ഓഫ്സെറ്റ് ഇൻഡക്സുകൾ, ഇൻവേർട്ടെഡ് ലിസ്റ്റുകൾ തുടങ്ങിയ സ്പേസ്-സെൻസിറ്റീവ് ഓർഡേർഡ് പൂർണ്ണസംഖ്യാ ശ്രേണി പ്രയോഗങ്ങൾക്ക് അനുയോജ്യം.

${ ./bench.md }

## ഫീച്ചറുകൾ

- ബിറ്റ്-പാക്കഡ് ലോ-ബിറ്റ് അറേയ്ക്കും യൂനറി-കോഡഡ് ഹൈ-ബിറ്റ് ബിറ്റ്മാപ്പിനും ചേർന്ന സേവരണം; സ്ഥലം ഏകാപിതവാദ കരമിതിയ്ക്ക് അടുത്താണ്
- `select1` ഇൻഡക്സിന്റെ നിരന്തര സാമ്പ്ലിംഗ്; സ്ഥിരസമയ റാൻഡം ആക്സസും വേഗതയുള്ള സൂക്ഷേത ഖരണവും പിന്തുണയ്ക്കുന്നു
- സീരിയലൈസേഷൻ ഫോർമാറ്റിന് മാജിക് നമ്പറും വെർഷൻ വാലിഡേഷനും ഉണ്ട്; ഡീകോഡിംഗ് ഘട്ടത്തിൽ നീളം, പാഡിംഗ് ബിറ്റുകൾ, സാമ്പിൾ ഇൻഡക്സ്, ഓവർഫ്ലോ ബോർഡർ, ഏകദിശകേന്ദ്രീകരണം എന്നിവ കർശനമായി പരിശോധിക്കുന്നു
- `EliasFanoRef` സീരിയലൈസ് ചെയ്ത ബൈറ്റുകൾ നേരിട്ട് ബോറോ ചെയ്യുന്നു; അധിക മെമ്മറി അലോഗേഷനോ അലൈൻമെന്റ് ആവശ്യകതയോ ഇല്ല
- പൂർണ്ണമായും സേഫ് Rust ഇംപ്ലിമെന്റേഷൻ; പൂജ്യം `unsafe`

## ഉപയോഗ ഡെമോ

```rust
use eliasfano::{EliasFano, EliasFanoRef};

fn main() {
  // ഏകദിശകേന്ദ്രീകൃത അനിരവധിക്കുന്ന ഓഫ്സെറ്റ് ശ്രേണി നിർമ്മിക്കുക, ഉദാ. SST ബ്ലോക്ക് ലോക്കേഷനുകളോ ഇൻവേർട്ടെഡ് ലിസ്റ്റുകളോ.
  let offset_li: Vec<u64> = (0..1024).map(|i| i * 4 + (i % 3)).collect();
  let ef = EliasFano::from_sorted(&offset_li).expect("encode sorted offsets");

  println!(
    "len={} bytes={} bits_per_entry={:.2}",
    ef.len(),
    ef.bytes(),
    ef.bits_per_entry()
  );

  // റാൻഡം റീഡും സൂക്ഷേത ഖരണവും.
  assert_eq!(ef.get(10), Some(offset_li[10]));
  assert_eq!(ef.next_geq(100), Some((25, offset_li[25])));

  // ബാച്ച് റാൻഡം റീഡ്.
  let query_li = [0, 7, 255, 1023, 2000];
  let mut out = [None; 5];
  ef.get_batch(&query_li, &mut out);
  println!("batch={out:?}");

  // സീരിയലൈസ് ചെയ്ത ബൈറ്റുകളിൽ നിന്ന് നേരിട്ട് ഹെരി-കോപ്പി വ്യൂ നിർമ്മിക്കുക.
  let raw = ef.to_bytes();
  let view = EliasFanoRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.max_val(), ef.max_val());
  assert!(view.iter().eq(offset_li.iter().copied()));
}
```

## ഇൻടർഫേസ് വിവരണം

- `EliasFano`: അടിസ്ഥാന സ്റ്റോറേജ് ഉള്ള കോഡിംഗ്/ഡീകോഡിംഗ് ഘടന; `from_sorted`, `from_bytes`, `to_bytes`, `encode_to`, `as_ref`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val`, `bytes`, `bits_per_entry` നൽകുന്നു
- `EliasFanoRef`: സീരിയലൈസ് ചെയ്ത ബൈറ്റുകളിലോ `EliasFano`-യിലോ അടിസ്ഥാനമാക്കിയുള്ള ഹെരി-കോപ്പി റീഡ്-ഓൺലി വ്യൂ; `from_bytes`, `get`, `get_batch`, `next_geq`, `iter`, `len`, `is_empty`, `max_val` നൽകുന്നു
- `Iter`: എല്ലാ മൂല്യങ്ങളും ക്രമത്തിൽ പര്യടനം ചെയ്യുന്ന ഇറ്ററേറ്റർ; `Iterator` ഉം `ExactSizeIterator` ഉം ഇംപ്ലിമെന്റ് ചെയ്യുന്നു
- `Error`: കോഡിംഗ് അല്ലെങ്കിൽ വാലിഡേഷൻ പരാജയപ്പെടുമ്പോൾ തിരികെ നൽകുന്ന എറർ എനൂം; `Display` ഉം `core::error::Error` ഉം ഇംപ്ലിമെന്റ് ചെയ്യുന്നു
