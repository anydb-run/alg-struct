# loser_tree

Saqlash mexanizmlari uchun birlashtirib siqish va ma'lumotlar bazasining tashqi saralashiga mo'ljalangan tekis massivli yutqazuvchilar daraxti kutubxonasi; to'liq xavfsiz Rust amalga oshirilishi bo'lib, `no_std` ni qo'llab-quvvatlaydi va tashqi bog'liqliklarsiz ishlaydi.

An'anaviy ikkilik dastada har safar element olib tashlanganda ikki baravar logarifmga teng bo'lgan maksimal taqqoslash sonidan farqli o'laroq, yutqazuvchilar daraxti har bir qadamdagi taqqoslash sonini `ceil(log2(k))` gacha kamaytiradi; kalitlar teng bo'lganda esa oqim raqamlari bo'yicha o'sish tartibida barqaror g'olibni tanlaydi. Bu LSM qatlamlarining ustunlik tartibi va SQL'ning barqaror birlashtirishiga tabiiy mos keladi.

## Xususiyatlar

- Tekis uzluksiz massiv joylashuvi: faqat ikki darajasi kattaligidagi yutqazuvchilar indeksi massivini saqlaydi, bu esa keshning lokaligini ajoyib ta'minlaydi
- Barqaror g'olibni tanlash semantikasi: kalitlar teng bo'lganda doimo raqami kichikroq bo'lgan kirish oqimi ustunlik bilan chiqariladi
- Qo'shimcha ko'chirishlarsiz almashtirish: `replace_winner` bir marta qayta ijro etish davomida olib tashlash va bo'sh o'rinni to'ldirishni bajaradi
- `unsafe` va bog'liqliklar yo'q, `no_std` hamda `alloc` ni qo'llab-quvvatlaydi

## Ishlatish namoyishi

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

## Interfeys tushuntirmasi

- `LoserTree::with_ord`: `Ord` asosida kichik ildizli yutqazuvchilar daraxtini tuzadi
- `LoserTree::new`: maxsus taqqoslash funksiyasi asosida yutqazuvchilar daraxtini tuzadi
- `peek_winner`, `replace_winner`, `pop_winner`: joriy g'olibni ko'rish, almashtirish va olib tashlash
- `stream_len`, `is_empty`: kirish oqimlari soni va ular tugaganligi holatini tekshirish
