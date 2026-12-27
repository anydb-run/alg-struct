# Baitų prefiksų indeksas

`PrefixIndex` sukuria nekintamus momentinius vaizdus dažnai skaitomoms, retai rašomoms maršrutizavimo ir prenumeratos lentelėms. Jis gretimas šakas išdėsto vienoje tęstinėje mazgų srityje, o bendrus kelius išsaugo tik vieną kartą. Užklausa atitiktį ieško vienu keliu, neskirdama atminties ir nepriklausydama nuo simbolių kodavimo.

## Naudojimas

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` nuo trumpiausio prie ilgiausio grąžina prefikso baitų skaičių ir nuorodą į reikšmę. Maršrutizavime pirmiausia atmetami nebegaliojantys įrašai, o po to renkamasis paskutinis elementas. Prenumeratoje išlaikomi visi atitinkantys elementai. Tuščias prefiksas atitinka bet kurį raktą, pasikartojantiems prefiksams imama paskutinė reikšmė, keli prenumeratoriai su tuo pačiu prefiksu turi būti pirmiausia sugrupuoti.

Kuriant pagal baitus atliekamas stabilus rikiavimas, o paskui – grupavimas pagal bendrus prefiksus. Užklausoje, sutikus vieną šaką arba mazgą, apimantį visus pirmuosius baitus, vieta nustatoma tiesiogiai; kituose mazguose taikoma dvinarė paieška, o palyginama visa žymos dalis. Šakų skaičių riboja vieno baito reikšmių intervalas, o laikas auga tiesiškai pagal rakto ilgį. Atnaujinus reikalinga iš naujo sukurti momentinį vaizdą, o perjungimo metu atmintį reikia rezervuoti ir senajam, ir naujajam indeksui bei kūrimo buferiui.
