# Indeksa pêşgirên byteyan

`PrefixIndex` ji bo tabloyên rêçêkirinê û aboneyiyê yên ku xwendin zêde û nivîsandina wan kêm e, snapshotek neguherbar ava dike. Ew şaxên cîran di navberên girêdanên li pey hev de dihewîne û rêya hevpar tenê carekê diparêze. Lêgerîn li ser rêyekê lihevhatinê dike, bîranîn veqetandine nake û bi kodkirina karakteran ve girêdayî nîne.

## Awayê bikaranînê

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` ji kurt ber bi dirêj ve hejmara byteyên pêşgirê û referansa nirxê vedigere. Rêçêkirin pêşî hêmanên bê-bandor filtre dike, paşê hêmana dawî digire. Aboneyî hemû lihevhatinan diparêze. Pêşgira vala bi her mifteyê re lihev tê; heke pêşgir dubare bibe, nirxa dawî tê girtin, û aboneyên pir ên bi heman pêşgirê divê pêşî werin komkirin.

Di dema avakirinê de, li gorî byteyan bi awayekî stabîl tê rêzkirin, paşê li gorî pêşgirên hevpar tê komkirin. Lêgerîn dema ku li şaxeke tenê an li girêdanekê rast tê ku hemû byteyên destpêkê tê qeverandin, rasterast cihê xwe destnîşan dike; ji bo girêdanên din lêgerîna nîvparçeyî tê bikaranîn, paşê hemû etîket tê berawirdkirin. Hejmara şaxan ji ber sînorên nirxên byteyekê tê sînorkirin, û dema pêwîst bi dirêjahiya mifteya lêgerînê re bi awayekî xêzikî zêde dibe. Nûvekirin pêdivî bi ji nû ve avakirina snapshotê heye; di dema veguherandinê de divê ji bo indeksên nû û kevn û herwiha buffera avakirinê bîranîn were veqetandin.
