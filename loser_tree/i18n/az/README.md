# loser_tree

Saxlama mühəndislərində birləşmə sıxlanması və verilənlər bazalarında xarici sıralanma üçün yastı massiv əsaslı uduzanlar ağacı kitabxanası; saf təhlükəsiz Rust reallaşdırması, `no_std` dəstəyi ilə, sıfır xarici asılılıq.

Ənənəvi ikili yığımda hər çıxarma əməliyyatı ən çox iki dəfə logaritmik müqayisə tələb etdiyi halda, uduzanlar ağacı hər addımda müqayisə sayını `ceil(log2(k))`-a endirir. Açarlar bərabər olduqda axın nömrələrinə görə artan sıraya uyğun sabit qalib müəyyənləşdirməsi edilməsi, LSM səviyyə prioritetləri və SQL sabit birləşdirməsinə təbii şəkildə uyğun gəlir.

## Xüsusiyyətlər

- Yastı, ardıcıl massiv düzümü: yalnız 2-nin dərəcəsi ölçüsündə bir uduzan indeksi massivi saxlayılır, keş lokalitesi yüksəkdir
- Sabit qalib müəyyənləşdirmə semantikasi: bərabər açarlar halında həmişə daha kiçik nömrəli giriş axını prioritetlə çıxış edir
- Sıfır əlavə kopyalama əvəzləməsi: `replace_winner` tək bir yenidən oynatma ərzində çıxarma və boşluğun doldurulmasını tamamlayır
- Sıfır `unsafe`, sıfır asılılıq; `no_std` və `alloc` dəstəyi

## İstifadə nümunəsi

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

## Arayüz izahı

- `LoserTree::with_ord`: `Ord` əsasında kiçik zirvəli uduzanlar ağacı qurur
- `LoserTree::new`: fərdi müqayisə funksiyası əsasında uduzanlar ağacı qurur
- `peek_winner`, `replace_winner`, `pop_winner`: cari qalibi görüntülə, əvəz et və çıxar
- `stream_len`, `is_empty`: giriş axınlarının sayını və tükənmişlik vəziyyətini sorğulayır
