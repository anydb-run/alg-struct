# Baitsiprefiksideks

`PrefixIndex` loob muutmatused pildid lugemisel intensiivsete ja kirjutamisel aeglaste suunamis- ning tellimustabelite jaoks. Naabrhaarangud paigutatakse järjestikustesse sõlmevahemikesse, jagatud tee salvestatakse ainult üks kord. Päring järgib ühte teed, ei eralda mälu ega sõltu tähemärgi kodeeringust.

## Kasutus

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` naasub lühemast pikemale prefiksite baitside arvude ja väärtuste viidete. Suunamisel filtreeritakse esmalt kehtetuks jäänud kirjed, seejärel võetakse viimane. Tellimus hoiab kõik sobivad. Tühine prefiks sobib suvalise võtmega, korduv prefiks kasutab viimast väärtust, sama prefikuga mitu tellijat tuleb esmalt grupeerida.

Ehitamisel sorteeritakse stabiilselt baitside järgi, seejärel jagatakse ühiste prefiksite järgi rühmadeks. Päring paigutab otse, kui kohtab ühehaarangulist või kõiki esimesi baitsid kaetavat sõlme; muudel sõlmedel kasutatakse binaarset otsingut, seejärel võrreldakse tervet silti. Haru arvu piirab ühe baitsi väärtuste ulatus, tööaeg kasvab päringu võtme pikkusega lineaarselt. Uuendamiseks tuleb pilt uuesti luua; vahetuse ajal tuleb vana ja uue indeksi ning ehitamispuhvri jaoks samaaegselt mälu varuda.
