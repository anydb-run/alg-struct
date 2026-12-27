# Byteprefiksindeks

`PrefixIndex` bygger uforanderlige øyeblikksbilder for rute- og abonnementstabeller med mange lesinger og få skrivinger. Den plasserer tilstøtende grener i sammenhengende nodeintervaller og lagrer felles stier bare én gang. Søk matcher langs én enkelt sti, allokerer ikke minne og er ikke avhengig av tegnkoding.

## Bruk

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` returnerer antallet byte i prefikset og referanser til verdiene, fra kort til lang. Ruter filtrerer først ut ugyldige oppføringer og tar deretter den siste. Abonnementer beholder alle treff. Et tomt prefiks matcher enhver nøkkel, ved gjentatte prefikser tas den siste verdien, og flere abonnenter med samme prefiks må grupperes først.

Ved oppbygging sorteres dataene stabilt etter byte, og deretter grupperes de etter felles prefikser. Når et søk treffer en node med én grein eller en node som dekker alle førstebyte, lokaliseres den direkte; andre noder bruker binærsøk, og deretter sammenlignes hele etiketten. Antallet grener begrenses av verdiområdet til én byte, og tidsbruken vokser lineært med lengden på søkenøkkelen. Oppdateringer krever at øyeblikksbildet bygges på nytt; under byttet må det reserveres minne til både den nye og den gamle indeksen samt til byggebuffere.
