# ptr_mph

Библиотека за минимално совршено хеширање со PtrHash за статични множества од единствени клучеви, поддржува `no_std` и позајмувачки поглед без копирање, користи [eliasfano](https://crates.io/crates/eliasfano) за компресија на преливното пресликување, обезбедува хеширање на бајтовски клучеви преку [ihash](https://crates.io/crates/ihash) и ги забрзува групното мешање на хешевите и пресметувањето на водечките вредности со [fearless_simd](https://crates.io/crates/fearless_simd).

Погодна е за сценарија како речични индекси, статички таблици за рутење и само за читање снимки од парови клуч–вредност, каде се бараат мала мемориска зафатеност и лоцирање со константно време.

${ ./bench.md }

## Карактеристики

- Користи водечки вредности со фиксна ширина и стратегија на раздвојување во кофи со дисбаланс 60/30, при што големите кофи се поставуваат прво и се комбинираат со ограничено каменче-прогонувачко хеширање
- Преливните слотови се кодираат со [eliasfano](https://crates.io/crates/eliasfano) како монотоно неопадечки низа и овозможуваат барања без копирање преку позајмување
- За време на изградбата се откриваат повторени хешеве и внесот се одбива за да се избегнат тивки судири
- Форматот за серијализација содржи магичен број и проверка на верзија, а во фаза на декодирање строго се проверуваат полјата во заглавјето, границите на должината и опсегот на преликуваните вредности
- Обезбедува `PtrMphRef` за директно позајмување на серијализираните бајтови, без дополнително распределување меморија и барања за порамнување
- Чиста и безбедна Rust имплементација, без ниту еден `unsafe`

## Пример за употреба

```rust
use ptr_mph::{PtrMph, PtrMphRef};

fn main() {
  // Изградба на табела за минимално совршено хеширање врз статично множество од стрингови клучеви.
  let key_li: Vec<String> = (0..1024).map(|i| format!("key-{i}")).collect();
  let mph = PtrMph::from_keys(&key_li).expect("build ptr_mph");

  println!(
    "len={} bytes={} bits_per_key={:.2}",
    mph.len(),
    mph.bytes(),
    mph.bits_per_key()
  );

  // Проверка дека секој клуч е единствено пресликуван во слот во опсегот 0..len.
  let mut seen = vec![false; key_li.len()];
  for key in &key_li {
    let idx = mph.index_key(key.as_bytes());
    assert!(!seen[idx]);
    seen[idx] = true;
  }

  // Групно мешање на индексите за барање со SIMD.
  let hash_li: Vec<u64> = (0..8).map(|i| ihash::hash64(key_li[i].as_bytes())).collect();
  let mut out = [0usize; 8];
  mph.index_batch(&hash_li, &mut out);
  println!("batch={out:?}");

  // Директна изградба на поглед без копирање од серијализираните бајтови.
  let raw = mph.to_bytes();
  let view = PtrMphRef::from_bytes(&raw).expect("decode zero-copy view");
  assert_eq!(view.len(), mph.len());
  for (i, &hash) in hash_li.iter().enumerate() {
    assert_eq!(view.index_hash(hash), out[i]);
  }
}
```

## Опис на интерфејсот

- `PtrMph`: минимално совршено хеширање што го поседува основното складиште, нуди `from_hashes`, `from_keys`, `index_hash`, `index_key`, `index_batch`, `len`, `is_empty`, `bytes`, `bits_per_key`, `to_bytes`, `from_bytes` и `as_ref`
- `PtrMphRef`: поглед без копирање, само за читање, заснован на серијализирани бајтови или `PtrMph`, нуди `from_bytes`, `index_hash`, `index_key`, `index_batch`, `len` и `is_empty`
- `Error`: еднсвна грешка што се вратува при неуспех на изградба или декодирање, имплементира `Display` и `core::error::Error`
