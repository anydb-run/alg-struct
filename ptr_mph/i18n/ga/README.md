# ptr_mph

Leabharlann mín-fhíorhaise PtrHash do thacar statach eochair uathúil, a thacaíonn le `no_std` agus radhairc iasachta gan chóipeáil, a úsáideann [eliasfano](https://crates.io/crates/eliasfano) chun ath-mhapáil bharrachais a chomhbhrú, a sholáthraíonn haseolaíocht eochair bhiteanna trí [ihash](https://crates.io/crates/ihash), agus a luascann meascán haseolaíochta buailleach agus ríomh luachanna treoracha le [fearless_simd](https://crates.io/crates/fearless_simd).

Oiriúnach do chásanna ar nós innéacsanna léicsinéite, táblaí r

${ ./bench.md }

## Arnéis

- Glacann sé le graonacha leithead seasta agus le straitéis bacadh dhé-ghéar 60/30; cuirtear na bacáin mhóra ar an gcéad dul síos i gcomhar le draithiú cúgach teoranta.
- Codóidtear na sleacna trasfille mar shluaigh mhonartha neamh-laghdaitheach trí [eliasfano](https://crates.io/crates/eliasfano), ag tacaíocht ceistanna ascuimh nialasacha.
- Scaoileann sé haisheanna déchlaonta i rith tógála agus dhiúltaíonn sé don inlacsa, chun bualadh ciúin a sheachaint.
- Cuimsíonn formáid na sleabhaíochta uimhir mhágach agus deimhniú leagan; bailíonn céim dhíchódaíochta go docht réimsí an cheannta, teorainneacha fad, agus raon luachanna maipithe arís.
- Cuirtear `PtrMphRef` ar fáil chun na bpiocaí sleabhaíochta a ascuimh go díreach, gan riachtanais dáilte cuimhne breise ná ailíne.
- Slíocht Rust shábháilte glan, nialas `unsafe`.

## Taispeántas Úsáide

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Tógann sé tábla haiseáin iomláin i bhfoirce bunaithe ar chomhphobal eochracha sreang staiticiúil.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Deimhníonn sé go mapeálann gach eochra go huathúil go sleacan laistigh de 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Úsáidtear ceisteanna innéacs meascán lastach SIMD.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Tógann sé amharc ascuimh nialasach go díreach ón bpiocaí sleabhaíochta.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Míniú Idirlín

- `PtrMph`: Tábla haiseáin iomláin i bhfoirce le stóráis íochtarach, a chuireann `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` ar fáil
- `PtrMphRef`: Amharc inléamh ascuimh nialasach bunaithe ar bpiocaí sleabhaíochta nó `PtrMph`, a chuireann `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` ar fáil
- `Error`: Earnáil earráide a fheictear nuair a theipfeadh ar thógáil nó ar dhíchódaíocht; fhréagaineann sí `Display` agus `core::error::Error`
