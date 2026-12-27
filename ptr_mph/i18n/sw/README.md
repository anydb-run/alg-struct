# ptr_mph

Maktaba ya PtrHash ya hashing kamili ya kiwango cha chini kwa seti tuli za funguo za kipekee, inayounga mkono `no_std` na mtazamo wa kukopa bila kunakili, hutumia [eliasfano](https://crates.io/crates/eliasfano) kubana ramani upya za kuzidi, hutoa hashing ya funguo za baiti kupitia [ihash](https://crates.io/crates/ihash), na kwa kutumia [fearless_simd](https://crates.io/crates/fearless_simd) huharakisha uchanganyaji wa hashing kwa wingi na ukokotoaji wa thamani za mwongozo.

Inafaa kwa fahirisi za kamusi, meza tulivu za urambazaji, picha za harakati za funguo-thamani zinazosomwa tu, na mazingira mengine yanayotafuta matumizi machache ya kumbukumbu na utambuzi wa muda thabiti.

${ ./bench.md }

## Sifa

- Hutumia thamani za mwongozo zenye upana thabiti na mkakati wa ugawaji wa ndoo wenye mkengeuko wa 60/30, ndoo kubwa huwekwa kwanza pamoja na ufukuaji wa cuckoo wenye kikomo
- Nafasi za kuzidi huwekwa kwa [eliasfano](https://crates.io/crates/eliasfano) kama mfuatano usiopungua kimonotoni, na kunaweza kufikiwa kwa maswali ya kukopa bila kunakili
- Wakati wa kujenga hutambua hashing zinazorudia na kukataa ingizo, ili kuepuka migongano ya kimya
- Umbizo la uandikishaji linajumuisha nambari ya uchawi na uthibitishaji wa toleo; hatua ya utafsiri huthibitisha kwa ukali sehemu za kichwa, mipaka ya urefu, na masafa ya thamani zilizopangwa upya
- Hutoa `PtrMphRef` ili kukopa moja kwa moja baiti zilizowekwa, bila mahitaji ya ziada ya ugawaji wa kumbukumbu na upatanishaji
- Utekelezaji wa Rust salama tupu, sifuri `unsafe`

## Onyesho la matumizi

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Jenga jedwali la hashing kamili la kiwango cha chini kutokana na seti tuli ya funguo za maneno.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Hakikisha kila funguo linapangwa kipekee kwenye nafasi ndani ya 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Tumia SIMD kuchanganya fahirisi za uchunguzi kwa wingi.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Jenga mtazamo wa kukopa bila kunakili moja kwa moja kutokana na baiti zilizowekwa.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Maelezo ya kiolesura

- `PtrMph`: Jedwali la hashing kamili la kiwango cha chini linalomiliki hifadhi ya msingi, hutoa `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, na `as_ref`
- `PtrMphRef`: Mtazamo wa kusoma tu bila kunakili unaotegemea baiti zilizowekwa au `PtrMph`, hutoa `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, na `is_empty`
- `Error`: Enum ya makosa inayorudishwa wakati wa kujenga na kutafsiri kunaposhindwa, inatekeleza `Display` na `core::error::Error`
