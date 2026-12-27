# Cyfeiriadur Rhagosodiad Byt

Mae `PrefixIndex` yn adeiladu lluniau anaddasadwy ar gyfer tablau rhuthro a thablau talysen sy'n darllen mwy na ddeilleisio. Mae'n gosod cangen gyfagos mewn cyfannau nod cysynol, ac yn cadw llwybrau cyffredin unwaith yn unig. Mae chwiliadau yn cyfateb ar hyd llwybr unig, heb yswirio cof, ac yn annibynnol ar godiad nodyn.

## Defnydd

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

Mae `matching` yn dychwelyd nifer bytiau rhagosodiad o'r byr i'r hir a chyfeirnod at y gwerth. Mae rhuthro'n hidlo eitemau annilys o'r cyntaf, yna'n cymryd yr eitem olaf. Mae talysen yn cadw pob cyferiad. Mae rhagosodiad gwag yn cyfateb unrhyw allwedd, mae rhagosodiadau atebol yn cymryd y gwerth olaf, a rhaid grwpedio mwy nag un manylyn o dan yr un rhagosodiad cyn defnydd.

Ar adeiladu, trefnir yn sefydlog yn ôl bytiau, yna grwpiair yn ôl rhagosodiad cyffredin. Pan fydd chwiliad yn cyrraedd nod sydd â un cangen neu'n gorchyfannu pob byt cyntaf, mae'n cael ei leoli'n uniongyrchol; defnyddir chwiliad dwyranol ar noding eraill, yna cymharir y label cyfan. Mae nifer y cangen yn cael ei gyfyngu gan ystod gwerthoedd un byt, ac mae amser yn cynyddu'n llinol gydag hyd allwedd chwiliad. Rhaid adadeiladu llun ar ddiweddaru, ac ar y trawsnewidiad rhaid gadael gofod i'r gyfeiriadur hen a'r newydd a'r bŵffer adeiladu ar yr un adeg.
