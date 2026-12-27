# Byteprefiks-indeks

`PrefixIndex` bygger uendringbare snapshott for lesetunge og skrivelette rutetabellar og abonnementstabellar. Han legg nabogreiner i samanhengande noderom og lagrar felles stiar berre ein gong. Oppsøkje matchar langs éin sti, allokjer ikkje minne og er uavhengig av teiknkoding.

## Bruk

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` gjev byte-talet og referansen til verdi for prefiksa frå kortaste til lengste. Rutetabellen filtrar først bort ugjeldande postar og tek så den siste. Abonnementet held på alle treff. Eit tomt prefiks passar med alle nøklar, ved dublett-prefiksk tek ein den siste verdien, og fleire abonnentar med same prefiks må først grupperast.

Ved oppbygging sorterer ein stabilt etter byte og grupperer deretter etter felles prefiks. Oppsøkje ligg rett til når ho møter nodar med éin grein eller som dekkjer alle fyrste-byte-verdiane; andre nodar brukar binærsøking og samanliknar så heile merkeordet. Talet på greiner er avgrensa av verdibreiða for éin byte, og tida aukar lineært med nøkkellengda. Oppdatering krev at snapshottet blir bygd på nytt, og under skiftet må minnet reserverast for både gammal og ny indeks samt byggebufferen samtidig.
