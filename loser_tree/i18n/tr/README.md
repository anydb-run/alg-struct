# loser_tree

Depolama motoru birleştirmeli sıkıştırma ve veritabanı dış sıralama için düz dizi tabanlı kaybeden ağacı kütüphanesi; saf güvenli Rust ile yazılmış, `no_std` destekli ve sıfır dış bağımlılıklıdır.

Geleneksel ikili yığın her sıradan çıkarma işleminde en fazla iki kat karşılaştırma gerektirirken, kaybeden ağacı her adımın karşılaştırma sayısını `ceil(log2(k))`'a sıkıştırır; anahtarlar eşitse akış numarasına göre artan sırada kararlı şekilde üstünlük belirler ve bu yapı, LSM katman önceliklendirme ile SQL kararlı birleştirmesiyle doğal uyum içindedir.

## Özellikler

- Düz devamlı dizi yerleşimi: yalnızca iki kuvveti boyutunda tek bir kaybeden dizin dizisi sürdürülür, önbellek yerelliği üstündür
- Kararlı üstünlük belirleme anlambilimi: eşit anahtar durumunda her zaman numarası daha küçük olan girdi akışı öncelikli olarak dışa verilir
- Sıfır ek kopya ile değiştirme: `replace_winner` sıradan çıkarımı ve boşluğun doldurulmasını tek bir yayılım adımında tamamlar
- Sıfır `unsafe` kullanım ve sıfır bağımlılık; `no_std` ile `alloc` desteklenir

## Kullanım demosu

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## Arayüz açıklaması

- `LoserTree::with_ord`: `Ord`'a dayalı min-yapıda kaybeden ağacı oluşturur
- `LoserTree::new`: Özelleştirilmiş karşılaştırma fonksiyonuna dayalı kaybeden ağacı oluşturur
- `peek_winner`, `replace_winner`, `pop_winner`: Mevcut kazananı görüntüleme, değiştirme ve sıradan çıkarma
- `stream_len`, `is_empty`: Girdi akışı sayısını ve tükenme durumunu sorgulama
