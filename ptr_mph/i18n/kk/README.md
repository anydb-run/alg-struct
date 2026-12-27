# ptr_mph

Статикалық бірегей кілттер жиынтығына арналған PtrHash минималды мінсіз хэш кітапханасы, `no_std` және нөлдік көшірулі тілсерпіндік көздерін қолдайды, [eliasfano](https://crates.io/crates/eliasfano) арқылы артық өнімдерді қайта бейімдеуді қысқартып, [ihash](https://crates.io/crates/ihash) арқылы байт кілттерінің хэшін ұсынады, ал [fearless_simd](https://crates.io/crates/fearless_simd) арқылы серіппелі хэш араласу мен бастауша мәндерді есептеуді жылдамдатады.

Сөздік индекстері, статикалық бағыттау кестелері, оқуға арналған кілт-мән snapshot-тары сияқты төмен жады жұмылдыру мен тұрақты уақытта орнықтыруды талап ететін қолданбаларға арналған.

${ ./bench.md }

## Мүмкіндіктер

- Тұрақты енді бастауша мәндер мен 60/30 қиғаш қаптау стратегиясын қолданады, ірі қаптарды басымдықпен орналастырып, шекаралы қызылғаш қуып шығаруды қолданады.
- Артық өнім орындары [eliasfano](https://crates.io/crates/eliasfano) арқылы монотонды кемімейтін тізбекке кодталады, нөлдік көшірулі тілсерпіндік сұраптануды қолдайды.
- Жинау кезінде қайталанған хэştir анықтап кірісті бас тарту, тынышсыз қақтығысты болдырмау.
- Сериалдану форматы магикалық сан мен нұсқаны тексеруді қамтиды, декодтау кезеңінде бастапқы талаптарды, ұзындық шектерін және қайта бейімдеу мәнінің қобдысын қатаң тексереді.
- `PtrMphRef` сериаланған байттарды тікелей тілсерпіп, қосымша жады бөлу және сәйкестік талаптары қажет емес.
- Таза қауіпсіз Rust орындауы, нөл `unsafe`.

## Пайдалану көрсетілімі

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Статикалық жол кілттері жиынтығына негізделген минималды мінсіз хэш кестесін құру.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Әр кілттің 0..len аясындағы орынға бірегей қарым-қатынас екенін тексеру.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // SIMD серіппелі араласу арқылы индексті сұраптану.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Сериаланған байттардан нөлдік көшірулі көзді тікелей құру.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Интерфейс сипаттамасы

- `PtrMph`: Төмендегі сақтау құрылымына ие минималды мінсіз хэш кестесі, `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes`, `as_ref` ұсынады.
- `PtrMphRef`: Сериаланған байттар не `PtrMph` негізіндегі нөлдік көшірулі оқуға ғана арналған көз, `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty` ұсынады.
- `Error`: Құру мен декодтау сәтсіз болғанда қайтарылатын қате enum-ы, `Display` және `core::error::Error` орындайды.
