# prefix_block

დეტერმინისტული ხელახლა დაწყების წერტილების პრეფიქსის ინკრემენტულად დალაგებული ბლოკების კოდირებისა და დეკოდირების ბიბლიოთეკა, რომელიც მხარს უჭერს `no_std`-სა და ნულ-კოპიურ სესხებულ ხედვებს.

იყენებს [eliasfano](https://crates.io/crates/eliasfano)-ს ხელახლა დაწყების წერტილების ბაიტოვანი ოფსეტების კომპაქტური ინდექსისთვის და [fearless_simd](https://crates.io/crates/fearless_simd)-ს მეზობელი გასაღებების საერთო პრეფიქსის სიგრძის ვექტორული გამოთვლისთვის; შესაფერისია SST-ის მონაცემთა ბლოკებისა და კომპაქტური ობიექტების მეტამონაცემთა ბლოკებისთვის.

${ ./bench.md }

## მახასიათებლები

- მკაცრად მოითხოვს, რომ ჩასაწერი გასაღებები ბაიტების მიხედვით ზრდადულად იყოს დალაგებული; უარყოფს გამეორებულ ან არამართებული თანმიმდევრობის გასაღებებს
- ხელახლა დაწყების ინტერვალის მიხედვით შეინახავს სრულ გასაღებებსა და პრეფიქსის ინკრემენტულ სუფიქსებს და ცვლადი სიგრძის მთელი რიცხვების კოდირებასთან ერთად ამცირებს გამეორებული პრეფიქსების ზარალს
- იყენებს Elias-Fano-ს კოდირებას ხელახლა დაწყების წერტილების ბაიტოვანი ოფსეტებისთვის; დეკოდირების მხარე ნულ-კოპიური ხედვის მეშვეობით ორმაგი ძიებით ადგენს მდებარეობას
- ბოლოს შეიცავს მაგიკ ნომერს, ვერსიას, რეზერვირებულ ნიშნულსა და სიგრძის შემოწმებას; შეკვეცილ, დაზიანებულ ან არამართებულ განლაგებაზე შეყვანისას მას შეცდომა უბრუნდება და არა კრახი
- `get` ძიებას უბანკო განაწილებით ასრულებს და სესხებულ მნიშვნელობათა სლაისს უბრუნებს; ორმხრივი კურსორი უზრუნველყოფს წინსვლასა და უკუწინსვლას
- სრულად უსაფრთხო Rust-ის განხორციელება, ნულ `unsafe`-ით

## გამოყენების მაგალითი

```rust
use prefix_block::{BlockBuilder, BlockRef};

fn main() {
  let mut builder = BlockBuilder::new();
  let mut raw_len = 0usize;

  // ჩაწერეთ მრავალტენდენტიანი ობიექტების
  for idx in 0..64u32 {
    let key = format!("tenant/acme/bucket/assets/2026/12/22/object-{idx:04}.bin");
    let val = format!("meta:{idx}");
    raw_len += key.len() + val.len();
    builder.push(key.as_bytes(), val.as_bytes()).expect("sorted key");
  }

  let encoded = builder.finish();
  println!(
    "entries=64 raw_bytes={raw_len} encoded_bytes={} ratio={:.2}x",
    encoded.len(),
    raw_len as f64 / encoded.len() as f64
  );

  // ნულოვანი კოპირებით ვალიდაცია და წერტილოვანი მოძიების შესრულება.
  let block = BlockRef::from_bytes(&encoded).expect("valid block");
  let target = b"tenant/acme/bucket/assets/2026/12/22/object-0023.bin";
  assert_eq!(block.get(target), Some(b"meta:23".as_slice()));
  assert_eq!(block.get(b"tenant/acme/missing"), None);

  // პირველი ისეთი გასაღების პოვნა, რომელიც მიზანს აღემატება ან მას უტოლდება, და შემდგომ ჩანაწერებზე მონახულება.
  let mut cursor = block.seek(b"tenant/acme/bucket/assets/2026/12/22/object-0060");
  while cursor.valid() {
    let k = core::str::from_utf8(cursor.key().unwrap_or(&[])).unwrap_or("");
    let v = core::str::from_utf8(cursor.val().unwrap_or(&[])).unwrap_or("");
    println!("{k} => {v}");
    cursor.advance();
  }
}
```

## ინტერფეისის აღწერა

- `DEFAULT_RESTART_INTERVAL`: restart point-ების შუალედის ნაგულისხმევი მუდმივა
- `BlockBuilder`: ბლოკის მშენებელი; უზრუნველყოფს `new`, `with_restart_interval`, `push`, `len`, `is_empty`, `finish`, `finish_into`
- `BlockRef`: სერიალიზებულ ბაიტებზე დაფუძნებული ნულოვანი კოპირების მხოლოდ-წაკითხვადი ხედი; უზრუნველყოფს `from_bytes`, `len`, `is_empty`, `restart_interval`, `get`, `seek`, `iter`
- `Cursor`: ორმხრივი კურსორი; უზრუნველყოფს `valid`, `key`, `val`, `advance`, `prev`, `seek_to_first`, `seek_to_last`
- `common_prefix_len`: ვექტორული ინსტრუქციების გამოყენებით ორი ბაიტური ნაჭრის ყველაზე გრძელი საერთო წინაპირის სიგრძის გამოთვლა
- `Error`: შეცდომის ენუმი, რომელიც ბლოკის შექმნისა და ვალიდაციის წარუმატებლობისას დაბრუნდება; ახორციელებს `Display` და `core::error::Error`
