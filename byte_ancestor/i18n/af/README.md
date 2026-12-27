# Byte-prefiksindeks

`PrefixIndex` bou onveranderlike foto's vir die leesdominant, skryfswak routetabel en intekentabel. Dit plaas aangrensende takke in aaneenlopende knoopintervalles; gedeelde paaie word slegs een keer gestoor. Die opvrag skik langs 'n enkele pad, sonder geheue-toewysing en onafhanklik van karakterkodering.

## Gebruik

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` keer van kort na lang die bytesaamte van die prefiks en die verwysing na die waarde terug. Routering filter eers ongeldige items uit en neem dan die laaste. Intekening behou alle treffings. 'n Leë prefiks skik met enige sleutel; dubbele prefikses neem die laaste waarde; verskeie intekenaars met dieselfde prefiks moet eers gegroepeer word.

By die bouproses word per byte stabiel gesorteer, daarna gegroeper volgens gemeenskaplike prefiks. Wanneer 'n opvrag 'n knoop met 'n enkel tak of een wat alle eerste bytes dek teenkom, word dit direk bereik; vir ander knoope word binaire soek gebruik en dan die volle etiket vergelyk. Die aantal takke is beperk deur die een-byte-waardegebied; die verloopstyd groei lineêr met die sleutellengte van die opvrag. Bywerkings vereis dat die foto herbou word; tydens oorskakel moet geheue gelyktydig vir die ou en nuwe indeks sowel as die boubuffer gereserveer word.
