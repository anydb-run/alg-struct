# ptr_mph

Китоби хеши минималӣ-мукаммали PtrHash барои маҷмӯи статикии калидҳои ягона, ки `no_std` ва намоиши бозниҳоди бекопияро дастгирӣ мекунад, бо истифода аз [eliasfano](https://crates.io/crates/eliasfano) харобаи аз ҳад зиёдатро фишурда, тавассути [ihash](https://crates.io/crates/ihash) хеши калидҳои байтиро таъмин мекунад ва бо [fearless_simd](https://crates.io/crates/fearless_simd) омехтаи хешҳои ҷамъбадар ва ҳисобкунии қиматҳои пешкашро тез мекунад.

Барои сценарҳое мувофиқ аст, ки дар индексҳои луғат, ҷадвалҳои роҳбарии статикӣ ва намоиши калид-қиматҳои фақатбароқкунӣ парсаи пастнамоии хотира ва ҷойгиркунии дар вақти доимиро дар назд доранд.

${ ./bench.md }

## Хусусиятҳо

- Истифодаи қиматҳои пешкаши паҳнои доимӣ ва стратегияи сабадбандии ҷоҳаи 60/30, ки сабадҳои калон аввал ҷойгир карда шуда, бо таҳқими чигӯи бо сарҳад мутобиқ аст
- Мавқеъҳои аз ҳад зиёд бо [eliasfano](https://crates.io/crates/eliasfano) ба пайдарпаии ягоназичаи напастшаванда кодакӣ карда шуда, пурсишҳои бозниҳоди бекопияро дастгирӣ мекунанд
- Ҳангоми сохтмон хешҳои такрорӣ муайян шуда, даромад рад карда мешавад, то бархӯрдҳои бехабар пешгирӣ шавад
- Шакли сериализатсия шумораи сиҳорӣ ва санҷиши нусҳаро дар бар мегирад, марҳилаи декодикатсия майдонҳои сар, сарҳадҳои дарозӣ ва мадори қиматҳои хароба-барокардориро бо қатъият санҷиш мекунад
- `PtrMphRef` байтҳои сериализатсияшударо мустақиман бозниҳод мекунад, бе зарурати ҷудокунии иловагии хотира ва талаботи мутобиқсозӣ
- Татбиқи комилан бехатари Rust, сифр `unsafe`

## Намуни истифода

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Хеши минималӣ-мукаммал барои маҷмӯи статикии калидҳои ретсӣ сохта мешавад.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Мӯҳим аст, ки ҳар калид ба мавқеъ дар даиҳи 0..len ба таври ягона равшан мешавад.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Бо истифода аз SIMD омехтаи ҷамъбадари пурсиши индексҳо иҷро мешавад.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Намоиши бекопия мустақиман аз байтҳои сериализатсия сохта мешавад.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Тавзеҳи интерфйс

- `PtrMph`: хеши минималӣ-мукаммали дорои захиيراتи поёнӣ, ки `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref`-ро пешниҳод мекунад
- `PtrMphRef`: намоиши бекопияи фақатбароқкунӣ, ки бар асоси байтҳои сериализатсия ё `PtrMph` аст, ки `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`-ро пешниҳод мекунад
- `Error`: аномалие, ки ҳангоми носозии сохтмон ва декодикатсия бармегардад, иҷрои `Display` ва `core::error::Error`-ро дорад
