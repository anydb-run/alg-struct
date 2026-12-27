# Bayt Önek Dizini

`PrefixIndex`, çok okunan az yazılan yönlendirme tabloları ve abonelik tabloları için değiştirilemez anlık görüntüler oluşturur. Bitişik dalları ardışık düğüm aralıklarında tutar; ortak yollar yalnızca bir kez saklanır. Sorgulama tek bir yol boyunca eşleştirme yapar, bellek tahsis etmez ve karakter kodlamasına bağlı değildir.

## Kullanım

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching`, kısa olandan uzuna doğru öneklerin bayt sayısını ve değer referanslarını döndürür. Yönlendirme önce geçersiz girdileri filtreler, ardından son öğeyi alır. Abonelikler tüm eşleşmeleri korur. Boş önek herhangi bir anahtarla eşleşir; tekrarlayan öneklerde son değer alınır ve aynı öneke sahip birden fazla abone öncelikle gruplandırılmalıdır.

Oluşturma sırasında baytlara göre kararlı bir sıralama yapılır, ardından ortak öneklere göre gruplandırılır. Sorgulama, tek dallı düğümlere veya tüm başlangıç baytlarını kapsayan düğümlere doğrudan erişir; diğer düğümlerde ikili arama kullanılır ve ardından tüm etiketler karşılaştırılır. Dal sayısı, tek bir baytın alabileceği değer aralığıyla sınırlıdır ve işlem süresi sorgulanan anahtarın uzunluğuyla doğrusal olarak artar. Güncellemeler anlık görüntünün yeniden oluşturulmasını gerektirir; geçiş sırasında hem eski hem de yeni dizinler ile oluşturma arabelleği için aynı anda bellek ayrılmalıdır.
