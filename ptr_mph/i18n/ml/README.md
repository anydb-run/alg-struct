# ptr_mph

സ്ഥിരമായ ഏകൈകത കീ സെറ്റുകൾക്ക് സമർപ്പിച്ച PtrHash മിനിമൽ പെർഫെക്റ്റ് ഹാഷ് ലൈബ്രറി; `no_std`-ഉം സീറോ-കോപ്പി ബോറോ വ്യൂകളും പിന്തുണയ്ക്കുന്നു. [eliasfano](https://crates.io/crates/eliasfano) ഉപയോഗിച്ച് ഓവർഫ്ലോ റീമാപ്പിംഗ് ഘനീഭവിപ്പിക്കുകയും, [ihash](https://crates.io/crates/ihash) വഴി ബൈറ്റ് കീ ഹാഷിംഗ് നൽകുകയും, [fearless_simd](https://crates.io/crates/fearless_simd) സഹായത്തോടെ ബാച്ച് ഹാഷ് മിക്സിംഗും ഗൈഡ് വാല്യൂ കണക്കുകൂട്ടലും വേഗപ്പെടുത്തുകയും ചെയ്യുന്നു.

ഡിഷണറി ഇൻഡക്സിംഗ്, സ്ഥിര റൂട്ടിംഗ് ടേബിളുകൾ, വായനയ്ക്കുമാത്രം കീ-വാല്യൂ സ്നാപ്ഷോട്ടുകൾ തുടങ്ങിയ കുറഞ്ഞ മെമ്മറി ഉപയോഗവും സ്ഥിരസമയ ലൊക്കേഷനും ലക്ഷ്യമിടുന്ന സാഹചര്യങ്ങൾക്ക് അനുയോജ്യം.

${ ./bench.md }

## സവിശേഷതകൾ

- നിശ്ചിത വീതിയുള്ള ഗൈഡ് വാല്യൂകളും 60/30 ഷിഫ്റ്റഡ് ബക്കറ്റിംഗ് തന്ത്രവും ഉപയോഗിക്കുന്നു; വലിയ ബക്കറ്റുകൾക്ക് മുൻഗണന നൽകുകയും പരിധിയുള്ള കുക്കൂ ഡ്രൈവ്-ഔട്ട് രീതി സഹായിക്കുകയും ചെയ്യുന്നു
- ഓവർഫ്ലോ സ്ലോട്ടുകൾ [eliasfano](https://crates.io/crates/eliasfano) ഉപയോഗിച്ച് മോണോട്ടോണിക് നോൺ-ഡിക്രീസിംഗ് ശ്രേണിയായി എൻകോഡ് ചെയ്യുന്നു; സീറോ-കോപ്പി ബോറോ ക്വറികൾ പിന്തുണയ്ക്കുന്നു
- നിർമാണ സമയത്ത് ആവർത്തിത ഹാഷുകൾ കണ്ടെത്തി ഇൻപുട്ട് നിരസിക്കുന്നു; മൗനികൊളിഷനുകൾ ഒഴിവാക്കുന്നു
- സീരിയലൈസേഷൻ ഫോർമാറ്റിൽ മാജിക് നമ്പറും വേർഷൻ ചെക്ക്സും ഉൾപ്പെടുന്നു; ഡീകോഡിംഗ് ഘട്ടത്തിൽ ഹെഡർ ഫീൽഡുകൾ, ദൈർഘ്യ പരിധികൾ, റീമാപ്പ് വാല്യൂ റേഞ്ച് എന്നിവ കർശനമായി പരിശോധിക്കുന്നു
- `PtrMphRef` സീരിയലൈസ് ചെയ്ത ബൈറ്റുകൾ നേരിട്ട് ബോറോ ചെയ്യാൻ നൽകുന്നു; അധിക മെമ്മറി അലോകേഷനോ അലൈൻമെന്റ് ആവശ്യകതകളോ വേണ്ടതില്ല
- പൂർണ്ണമായും സുരക്ഷിതമായ Rust നടപ്പിലാക്കൽ; ഒരു `unsafe` ഉപയോഗവുമില്ല

## ഉപയോഗ ഉദാഹരണം

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // സ്ഥിര സ്ട്രിംഗ് കീ സെറ്റിൽ അടിസ്ഥാനമാക്കി മിനിമൽ പെർഫെക്റ്റ് ഹാഷ് ടേബിൾ നിർമിക്കുക.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // ഓരോ കീയും 0..len പരിധിയിലുള്ള ഏക സ്ലോട്ടിലേക്ക് മാപ്പ് ചെയ്യുന്നുവെന്ന് പരിശോധിക്കുക.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD ഉപയോഗിച്ച് ബാച്ച് മിക്സ് ചെയ്ത് ക്വറി ഇൻഡക്സുകൾ കണക്കാക്കുക.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // സീരിയലൈസ് ചെയ്ത ബൈറ്റുകളിൽ നിന്ന് നേരിട്ട് സീറോ-കോപ്പി വ്യൂ നിർമിക്കുക.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## ഇന്റർഫേസ് വിവരണം

- `PtrMph`: അടിസ്ഥാന സ്റ്റോറേജ് ഉള്ള മിനിമൽ പെർഫെക്റ്റ് ഹാഷ് ടേബിൾ; `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` എന്നിവ നൽകുന്നു
- `PtrMphRef`: സീരിയലൈസ് ചെയ്ത ബൈറ്റുകളിലോ `PtrMph`-ൽ അധിഷ്ഠിതമായ സീറോ-കോപ്പി വായനയ്ക്കുമാത്രം വ്യൂ; `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` എന്നിവ നൽകുന്നു
- `Error`: നിർമാണത്തിലും ഡീകോഡിംഗിലും പരാജയപ്പെടുമ്പോൾ തിരികെ നൽകുന്ന എറർ എൻയൂ; `Display`-ഉം `core::error::Error`-ഉം നടപ്പിലാക്കുന്നു
