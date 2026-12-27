# flat_ht

Verilənlər bazası has bağlantısı, has aqreqasiyası və təkrarlanmaları aradan qaldırma operatorlarına yönəlmiş vektorlu axtarış üçün yastı has cədvəl kitabxanası; tam təhlükəsiz Rust reallaşdırmasıdır və `no_std` dəstəyi təklif edir. [fearless_simd](https://crates.io/crates/fearless_simd) vasitəsilə eyni anda 16 nəzarət baytını paralel şəkildə uyğunlaşdırır, 7 bitlik fingerprint və 87.5% maksimum yüklənmə amili ilə keş uyğunluq sıxlığını artırır.

## Xüsusiyyətlər

- 16 yuvalı vektorlu nəzarət qrupu：`match_byte` nəzarət baytlarını paralel şəkildə süzərək, bir keş sətiri oxuması ilə etibarsız axtarışların böyük əksəriyyətini aradan qaldırır
- `FlatMultiMap`：daxili inteqrasiya olunmuş sətir-zəncirli siyahı；has yuvalarına görə yüklənməni hesablayır，təkrarlanan açarların yığılması mənasız genişləndirməyə səbəb olmur，32 bitlik indeks həddi aşdıqda isə aydın xəta qaytarır
- `FlatGroupTable`：has aqreqasiyası və təkrarlanmaların aradan qaldırılması üçün ardıcıl sıx qrup nömrələri ayırır；açar məlumatları kopyalanmadan xarici sütun formatında və ya yaddaş havuzu buferində saxlanılır
- `unsafe` istifadəsi olmadan reallaşdırılıb；`no_std` və `alloc` dəstəyi təklif edilir

## İstifadə nümunəsi

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Has bağlantısının qurulma tərəfində çoxqiymətli mapping；təkrarlanan açarları və boş sətirləri dəstəkləyir.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Has aqreqasiyası və təkrarlanmaların aradan qaldırılması üçün ardıcıl qrup nömrələri cədvəli.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Arayüz izahı

- `FlatMultiMap` və `ChainIter`：çoxqiymətli sətir-zəncirli has cədvəli və zəncirvari iterator；`push_many`、`lookup`、`probe`、`probe_batch`、`clear`、`release` metodlarını təqdim edir
- `FlatGroupTable`：sıx qrup nömrələri has cədvəli；`find`、`find_or_insert`、`clear` metodlarını təqdim edir
- `match_byte`：16 baytlıq nəzarət qrupu üçün vektorlu uyğunlaşdırma funksiyası
- `Error`：indeks həddi aşma xətası enumu
