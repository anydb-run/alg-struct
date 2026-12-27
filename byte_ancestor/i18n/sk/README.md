# Index predpony bajtov

`PrefixIndex` vytvorí nemenný snímok smerovacej tabuľky a tabuľky odberov, ktoré sú určené pre vysoké čítanie a nízke zapisovanie. Susedné vetvy umiestňuje do spojitých intervalov uzlov a spoločné cesty ukladá iba raz. Vyhľadávanie prebieha pozdĺž jednej cesty bez pridelenia pamäte a bez závislosti od kódovania znakov.

## Použitie

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` vracia počet bajtov predpony a odkaz na hodnotu od najkratšej po najdlhšiu predponu. Smerovacia tabuľka najprv odfiltruje neplatné položky a potom vezme poslednú z nich. Odbery zachovávajú všetky zhody. Prázdna predpona zodpovedá ľubovoľnému kľúču, pri opakujúcich sa predponách sa berie posledná hodnota a viacerých odberateľov s rovnakou predponou treba najprv zoskupiť.

Pri vytváraní sa údaje stabilne zoradia podľa bajtov a následne sa zoskupia podľa spoločných predpon. Ak vyhľadávanie narazí na vetvu s jediným odnožom alebo na uzol pokrývajúci všetky úvodné bajty, nájde cieľ priamo; v ostatných uzloch použije binárne vyhľadávanie a potom porovná celý štítok. Počet vetiev je obmedzený rozsahom hodnôt jedného bajtu a čas potrebný na operáciu rastie lineárne s dĺžkou vyhľadávaného kľúča. Aktualizácie vyžadujú prebudovanie snímku, preto je počas prepínania potrebné vyhradiť pamäť súčasne pre starý aj nový index a vyrovnávaciu oblasť na vytvorenie nového indexu.
