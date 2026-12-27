# Bayt prefiksi indeksi

`PrefixIndex` ko'p o'qiladigan, kam yoziladigan marshrutlash va obuna jadvallari uchun o'zgarmas snaypshot yaratadi. U qo'shna tarmoqlarni ketma-ket tugun oraliqlariga joylashtiradi, umumiy yo'llar esa faqat bir marta saqlanadi. Qidiruv bitta yo'l bo'ylab moslashtiriladi, xotira ajratilmaydi va belgilar kodlashiga bog'liq emas.

## Ishlatish tartibi

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` qisqasidan uzuniga qarab prefiksning bayt soni va qiymatga havolani qaytaradi. Marshrutlash avval amal qilish muddati tugagan yozuvlarni saralab tashlaydi, keyin so'nggi elementni oladi. Obuna esa barcha mos keladigan yozuvlarni saqlab qoladi. Bo'sh prefiks istalgan kalitga mos keladi, takroriy prefikslardan so'nggi qiymat olinadi, bir xil prefiksga ega ko'plab obunachilar esa avval guruhlanishi kerak.

Tuzilish paytida baytlar bo'yicha barqaror saralash, keyin esa umumiy prefikslar bo'yicha guruhlash amalga oshiriladi. Qidiruv bitta tarmoqli tugun yoki barcha boshlang'ich baytlarni qamrab oluvchi tugun bilan uchrashsa, bevosita joylashuv aniqlanadi; boshqa tugunlarda esa ikkilik qidiruv qo'llanib, keyin butun teg belgisi taqqoslanadi. Tarmoqlar soni bir bayt oladigan qiymatlar diapazoni bilan cheklanadi, bajarilish vaqti esa qidiruv kaliti uzunligiga nisbatan chiziqli ravishda oshadi. Yangilash snaypshotni qayta yaratishni talab qiladi; almashtirish davomida yangi va eski indekslar, shuningdek, tuzish buferi uchun bir vaqtning o'zida xotira ajratilishi kerak.
