# prefix_block

નિશ્ચિત રીસ્ટાર્ટ-પોઇન્ટ પ્રીફિક્સ-ઇન્ક્રિમેન્ટ ક્રમબદ્ધ બ્લોક કોડેક લાઇબ્રેરી, `no_std` અને ઝીરો-કોપી બોરોય્ડ વ્યૂ સપોર્ટ કરે છે.

[eliasfano](https://crates.io/crates/eliasfano) નો ઉપયોગ કરીને રીસ્ટાર્ટ-પોઇન્ટના બાઇટ ઑફસેટને કોમ્પેક્ટ રીતે ઇન્ડેક્સ કરે છે, [fearless_simd](https://crates.io/crates/fearless_simd) નો ઉપયોગ કરીને આસપાસની કીઓના સામાન્ય પ્રીફિક્સની લંબાઈ વેક્ટરાઇઝ્ડ ગણતરી કરે છે, SST ડેટા બ્લોકો અને કોમ્પેક્ટ ઑબ્જેક્ટ મેટાડેટા બ્લોકો માટે યોગ્ય છે.

${ ./bench.md }

## લક્ષણો

- લખાતી કીઓ બાઇટ ક્રમ મુજબ વધતી હોવી આવશ્યક છે, ડુપ્લિકેટ કે ગેરક્રમી કીઓ સ્વીકારાતી નથી
- રીસ્ટાર્ટ અંતર મુજબ સંપૂર્ણ કી અને પ્રીફિક્સ-ઇન્ક્રિમેન્ટ સફિક્સ સંગ્રહ કરે છે, વેરિએબલ-લેન્થ ઇન્ટિજર એન્કોડિંગ સાથે મળીને પુનરાવર્તિત પ્રીફિક્સનો ખર્ચ ઘટાડે છે
- Elias-Fano એન્કોડિંગ વડે રીસ્ટાર્ટ-પોઇન્ટના બાઇટ ઑફસેટને કોડ કરે છે, ડિકોડિંગ પક્ષ ઝીરો-કોપી વ્યૂ દ્વારા બાઇનરી શોધ કરીને સ્થાન નક્કી કરે છે
- અંતે મેજિક નંબર, વર્ઝન, રિઝર્વ્ડ ફ્લેગ અને લંબાઈ ચેકસમ સામેલ છે; કપાયેલ, બગડેલ કે અમાન્ય લેઆઉટ ઇનપુટ માટે ક્રેશ વિના ત્રુટિ પાછી આપે છે
- `get` હીપ એલોકેશન વિના શોધ કરીને બોરોય્ડ વેલ્યુ સ્લાઇસ પાછી આપે છે, ક્રમીક અને વ્યસ્ત-ક્રમીક ટ્રાવર્સલ માટે ડ્યુઅલ-ડાયરેક્ટેશન કર્સર સપોર્ટ આપે છે
- પૂર્ણપણે સેફ Rust અમલ, કોઈ `unsafe` નથી

## ઉપયોગનું દૃષ્ટાંત

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // બાઇટ ક્રમ મુજબ કડકપણે વધતી મલ્ટિ-ટેનન્ટ ઑબ્જેક્ટ કીઓ લખો.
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

  // ઝીરો-કોપી ચેક કરીને પોઇન્ટ લુકઅપ ચલાવો.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // લક્ષ્ય કરતાં મોટી અથવા સમાન પ્રથમ કી સુધી પહોંચો અને પાછળની દિશામાં ટ્રાવર્સ કરો.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ઇન્ટરફેસ વર્ણન

- `DEFAULT_RESTART_INTERVAL`: ડિફૉલ્ટ રીસ્ટાર્ટ-પોઇન્ટ અંતરનો કોન્સ્ટન્ટ
- `BlockBuilder` : બ્લોક બિલ્ડર, જે `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into` પ્રદાન કરે છે
- `BlockRef` : સિરિલાઇઝ્ડ બાઇટ્સ પર આધારિત ઝીરો-કોપી રીડ-ઓનલી વ્યૂ, જે `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter` પ્રદાન કરે છે
- `Cursor` : દ્વિદિશાત્મક ગ્રાસર, જે `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last` પ્રદાન કરે છે
- `common_prefix_len` : વેક્ટર ઇન્સ્ટ્રક્શન પર આધારિત, બે બાઇટ સ્લાઇસની સૌથી લાંબી સામાન્ય પૂર્વધારી લંબાઈની ગણતરી કરે છે
- `Error` : બિલ્ડ અને ચકાસણી નિષ્ફળ જાય ત્યારે પરત થતી ટ્રેલ્ડિટ એન્યુમરેશન, જે `Display` અને `core::error::Error` અમલમાં મૂકે છે
