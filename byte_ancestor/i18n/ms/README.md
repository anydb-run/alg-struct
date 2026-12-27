# Indeks awalan bait

`PrefixIndex` membina petikan tak berubah bagi jadual penghalaan dan langganan yang lebih banyak dibaca daripada ditulis. Ia meletakkan cabang bersebelahan dalam selang nod berterusan, dan hanya menyimpan satu salinan laluan sepunya. Pencarian padan mengikut satu laluan tanpa memperuntukkan memori atau bergantung pada pengekodan aksara.

## Penggunaan

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` mengembalikan bilangan bait awalan dan rujukan kepada nilai, dari yang terpendek ke yang terpanjang. Penghalaan menapis entri lapuk dahulu, kemudian mengambil entri terakhir. Langganan mengekalkan semua padanan. Awalan kosong memadankan sebarang kunci; jika awalan berulang, nilai terakhir yang diambil; pelanggan yang berkongsi awalan yang sama perlu dikelompokkan dahulu.

Semasa pembinaan, ia disusun secara stabil mengikut bait, kemudian dikelompokkan mengikut awalan sepunya. Apabila pencarian menemui nod bercabang tunggal atau nod yang meliputi semua bait pertama, ia terus menentukan kedudukan; nod lain menggunakan carian dwipartit, diikuti perbandingan keseluruhan label. Bilangan cabang dihadkan oleh julat nilai satu bait, dan masa yang diambil meningkat secara linear mengikut panjang kunci carian. Kemas kini memerlukan pembinaan semula petikan; semasa peralihan, memori perlu diperuntukkan serentak untuk indeks lama dan baharu serta penimbal pembinaan.
