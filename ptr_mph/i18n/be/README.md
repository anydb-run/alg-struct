# ptr_mph

Бібліятэка мінімальнага ідэальнага хэшавання PtrHash для статычных мностваў унікальных ключоў; падтрымлівае `no_std` і пазычныя віды без капіравання, выкарыстоўвае [eliasfano](https://crates.io/crates/eliasfano) для сціскання пераадрасацыі пры перапаўненні, забяспечвае хэшаванне байтавых ключоў праз [ihash](https://crates.io/crates/ihash) і паскарае пакетнае змяшэнне хэшаў ды вылічэнне кіруючых значэнняў з дапамогай [fearless_simd](https://crates.io/crates/fearless_simd).

Падыходзіць для слоўнікавых індексаў, статычных табліц маршрутызацыі, здымкаў ключ-значэнне толькі для чытання ды іншых сцэнарыяў, дзе важныя нізкае спажыванне памяці і пазіцыянаванне за канстантны час.

${ ./bench.md }

## Асаблівасці

- Выкарыстоўвае кіруючыя значэнні фіксаванай шырыні і стратэгію разбіцця на бакеты з перакосам 60/30; вялікія бакеты размяшчаюцца першымі, а для выдалення прымяняецца абмежаваная версія алгарытму cuckoo
- Ячэйкі перапаўнення кадуецца з дапамогай [eliasfano](https://crates.io/crates/eliasfano) ў манатонна неспадальную паслядоўнасць, што дазваляе выконваць запыты без капіравання
- На этапе пабудовы выяўляюцца дублюючыя хэшы, і ўводныя даныя адхіляюцца, каб пазбегнуць ціхіх супярэчнасцяў
- Фармат серыялізацыі ўключае магічнае значэнне і праверку версіі; на этапе дэкадавання строга праверяюцца палі загалоўка, межы даўжыні ды дыяпазоны значэнняў пераадрасацыі
- Прадастаўляе `PtrMphRef` для прамой пазыкі серыялізаваных байтаў без дадатковага выдзялення памяці і патрабаванняў да выраўноўвання
- Чыстая бяспечная рэалізацыя на Rust без выкарыстання `unsafe`

## Прыклад выкарыстання

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Стварыць табліцу мінімальнага ідэальнага хэшавання на аснове статычнага мноства ключоў-радкоў.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Праверыць, што кожны ключ адназначна адлюстроўваецца ў ячэйку з нумарам 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Пакетна змяшаць індексы запытаў з дапамогай SIMD.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Сфарміраваць від без капіравання непасрэдна з серыялізаваных байтаў.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Апісанне інтэрфейсаў

- `PtrMph`: табліца мінімальнага ідэальнага хэшавання з базавым сховішчам, якая прадастаўляе `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` і `as_ref`
- `PtrMphRef`: толькі для чытання від без капіравання на аснове серыялізаваных байтаў або `PtrMph`, які прадастаўляе `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` і `is_empty`
- `Error`: пералік памылак, які вяртаецца пры няўдачах пабудовы або дэкадавання і рэалізуе `Display` ды `core::error::Error`
