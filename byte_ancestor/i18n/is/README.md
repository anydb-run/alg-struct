# Bítasíu-vísir

`PrefixIndex` býr til augnabliksmyndir fyrir leiðslutöflur og áskráratöflur þar sem lest er miklu meiri en ritun. Nágrannagreinar liggja á samfelldum hnútaslötum og algengar leiðir eru geymdar aðeins í einu skipti. Leit fer eftir einni leið án minnisúthluta og án háðrar táknsetningar.

## Notkun

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` skilar fjölda bíta í forsíunum og vísun í gildið, raðað frá stystri að lengstu. Leiðsla eykur fyrst ógildum gögnum og tekur þá seinnasta lið. Áskrárnir halda öllum niðurstöðum. Tóm forsíu passar við hvern lykil, endurtekin forsíu tekur síðasta gildið, og fleiri en ein áskrifandi með sömu forsíu verða fyrst flokkaðir.

Við uppbyggingu er stöðug röðun eftir bítum og svo flokking eftir algengri forsíu. Þegar leit kemur yfir hnút með einni grein eða sem nær yfir alla mögulega fyrstu bíta, er bein staðsetning. Fyrir aðra hnúta er tvíleitaferli notað og síðan borið saman allan merkingshluta. Fjölda greina er takmarkað af gildasviði eints bíta, og tími vex lineært með lengd leitarlykil. Endurgerð augnabliksmyndar er nauðsynleg við uppfærslur, og við skipti þarf að geysa minni fyrir gömlan og nýjan vís og uppbyggingarbúff samtímis.
