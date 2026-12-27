# Index bajtových předpon

`PrefixIndex` sestavuje neměnné snímky směrovacích a předplatitelských tabulek určených pro časté čtení a vzácný zápis. Sousední větve umístí do neprodlených intervalů uzlů a společnou cestu ukládá pouze jednou. Dotaz provádí shodu podél jediné cesty, nealokuje paměť a nezávisí na kódování znaků.

## Použití

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` vrací od nejkratší k nejdelší předponě počet jejích bajtů a odkaz na hodnotu. Směrování nejprve odfiltruje neplatné položky a poté vezme poslední. Předplatitelská stránka zachovává všechny shody. Prázdná předpona odpovídá libovolnému klíči, opakování předpony bere poslední hodnotu a více předplatitelů se stejnou předponou musí být nejprve seskupeno.

Při sestavování se data stabilně seřadí podle bajtů a poté seskupí podle společných předpon. Dotaz u uzlu s jedinou větví nebo u uzlu pokrývajícího všechny možné první bajty lokalizuje přímo; u ostatních uzlů použije binární vyhledávání a následně porovná celý štítek. Počet větví je omezen rozsahem hodnot jednoho bajtu a doba zpracování roste lineárně s délkou hledaného klíče. Aktualizace vyžaduje přestavbu snímku a během přepínání je nutné zároveň rezervovat paměť pro starý i nový index a pro vyrovnávací paměť při sestavování.
