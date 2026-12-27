# prefix_block

നിർണായക റീസ്റ്റാർട്ട് പോയിന്റ് പ്രീഫിക്സ് ഇൻക്രിമെൻ്റൽ ഓർഡേർഡ് ബ്ലോക്ക് എൻകോഡിംഗ്/ഡീകോഡിംഗ് ലൈബ്രറി; `no_std` ഉം സീറോ-കോപ്പി ബോറോ വ്യൂകളും പിന്തുണയ്ക്കുന്നു.

[eliasfano](https://crates.io/crates/eliasfano) ഉപയോഗിച്ച് റീസ്റ്റാർട്ട് പോയിന്റുകളുടെ ബൈറ്റ് ഓഫ്സറ്റുകൾ കോംപാക്ടായി ഇൻഡെക്സ് ചെയ്യുന്നു; [fearless_simd](https://crates.io/crates/fearless_simd) ഉപയോഗിച്ച് അടുത്തടുത്ത കീകൾ പങ്കിടുന്ന പ്രീഫിക്സിന്റെ ദൈർഘ്യം വെക്ടർ റീകിപ്ലേഷനിലൂടെ കണക്കാക്കുന്നു; SST ഡാറ്റാ ബ്ലോക്കുകൾക്കും കോംപാക്ട് ഒബ്ജക്ട് മെറ്റാഡാറ്റാ ബ്ലോക്കുകൾക്കും അനുയോജ്യം.

${ ./bench.md }

## സവിശേഷതകൾ

- എഴുതുന്ന കീകൾ ബൈറ്റ് ക്രമത്തിൽ കർശനമായി വർധിക്കണമെന്ന് നിർബന്ധിക്കുന്നു; ആവർത്തനമുള്ളതോ ക്രമം തെറ്റിയതോ ആയ കീകൾ നിരസിക്കുന്നു
- റീസ്റ്റാർട്ട് ഇന്റർവലിന് അനുസരിച്ച് പൂർണ്ണ കീകളും പ്രീഫിക്സ് ഇൻക്രിമെൻ്റൽ സഫിക്സുകളും സംഭരിക്കുന്നു; വേരിയബിൾ-ലെങ്ത് ഇന്റീജർ എൻകോഡിംഗ് സംയോജിപ്പിച്ച് ആവർത്തിത പ്രീഫിക്സ് ഓവർഹെഡ് കുറയ്ക്കുന്നു
- Elias-Fano എൻകോഡിംഗ് ഉപയോഗിച്ച് റീസ്റ്റാർട്ട് പോയിന്റുകളുടെ ബൈറ്റ് ഓഫ്സറ്റുകൾ എൻകോഡ് ചെയ്യുന്നു; ഡീകോഡിംഗ് ഭാഗം സീറോ-കോപ്പി വ്യൂ വഴി ബൈനറി സർച്ചിലൂടെ ലൊക്കേഷൻ കണ്ടെത്തുന്നു
- അഗ്രേറ്റിൽ മാജിക് നമ്പർ, വേർഷൻ, റിസർവ്ഡ് ഫ്ലാഗുകൾ, ലെങ്ത് പരിശോധന എന്നിവ ഉൾപ്പെടുന്നു; ട്രങ്കേറ്റ് ചെയ്തതോ നാശം സംഭവിച്ചതോ അസാധുവായ ലേഔട്ടുള്ളതോ ആയ ഇൻപുട്ടുകൾക്ക് എറർ തിരിച്ചയച്ച് ക്രാഷ് ഉണ്ടാക്കാതിരിക്കുന്നു
- `get` ഹീപ്പ് അലോകേഷൻ ഇല്ലാതെ ലുക്ക്-അപ്പ് നടത്തി ബോറോഡ് വാല്യൂ സ്ലൈസ് തിരിച്ചയ്ക്കുന്നു; ക്രമത്തിലെയും പ്രതിക്രമത്തിലെയും ട്രാവേഴ്സലിന് ഇരുദിശാ കർസർ നൽകുന്നു
- പൂർണ്ണമായും സെഫ് സി Rust ഇംപ്ലിമെൻറേഷൻ, `unsafe` ഇല്ല

## ഉപയോഗ ഡെമോ

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // ബൈറ്റ് ക്രമത്തിൽ കർശനമായി വർധിക്കുന്ന മൾട്ടി-ടെനൻ്റ് ഒബ്ജക്ട് കീകൾ എഴുതുന്നു.
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // സീറോ-കോപ്പി പരിശോധനയും പോയിൻ്റ് ലുക്ക്-അപ്പും നടത്തുന്നു.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // ലക്ഷ്യത്തോട് തുല്യമോ അതിലും വലുതോ ആയ ആദ്യ കീയിലേക്ക് നീങ്ങി പിന്നോട്ട് ട്രാവേഴ്സ് ചെയ്യുന്നു.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ഇന്റർഫേസ് വിശദീകരണം

- `DEFAULT_RESTART_INTERVAL`: ഡീഫോൾട്ട് റീസ്റ്റാർട്ട് പോയിന്റ് ഇന്റർവൽ കോൺസ്റ്റന്റ്
- `BlockBuilder`: ബ്ലോക്ക് ബിൽഡർ; `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` എന്നിവ നൽകുന്നു
- `BlockRef`: സീരിയാലൈസ് ചെയ്ത ബൈറ്റുകളെ അടിസ്ഥാനമാക്കിയ സീറോ-കോപ്പി റീഡ്-ഓൺലി വ്യൂ; `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` എന്നിവ നൽകുന്നു
- `Cursor`: ഇരുദിശാ കർസർ; `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` എന്നിവ നൽകുന്നു
- `common_prefix_len`: വെക്ടർ ഇൻസ്റ്റ്ർക്ഷനുകൾ ഉപയോഗിച്ച് രണ്ട് ബൈറ്റ് സ്ലൈസുകൾ പങ്കിടുന്ന ഏറ്റവും നീളമുള്ള പ്രീഫിക്സിന്റെ ദൈർഘ്യം കണക്കാക്കുന്നു
- `Error`: ബിൽഡും വാലിഡേഷനും പരാജയപ്പെടുമ്പോൾ തിരിച്ചയ്ക്കുന്ന എറർ എനം; `Display` ഉം `core::error::Error` ഉം ഇംപ്ലിമെൻ്റ് ചെയ്യുന്നു
