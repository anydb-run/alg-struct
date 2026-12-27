# Indekso de bajtaj prefiksoj

`PrefixIndex` konstruas nemuteblajn momentbildojn por ruto- kaj abonotabeloj, kiujn oni ofte legas sed malofte skribas. Ĝi metas apudajn branĉojn en sinsekvajn nodintervalojn kaj konservas nur unu kopion de la komuna vojo. Serĉado kongruas laŭ unu vojo, sen memoralokigo kaj sen depende de znakokodo.

## Uzo

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` redonas de la plej mallonga al la plej longa la nombron de bajtoj de la prefikso kaj referencon al la valoro. La ruto unue filtras nevalidajn enirojn, poste prenas la lastan. La abonaro konservas ĉiujn kongruojn. Malplena prefikso kongruas kun ajna ŝlosilo; ĉe ripetaj prefiksoj oni prenas la lastan valoron, kaj pluraj abonoj kun sama prefikso devas esti unue grupigitaj.

Dum konstruado la elementoj estas stabile ordigitaj laŭ bajtoj, poste grupigitaj laŭ komuna prefikso. Serĉado rekte lokalizas la celon, kiam ĝi renkontas unubranĉan nodon aŭ nodon kovrantan ĉiujn komencajn bajtojn; ĉe aliaj nodoj ĝi uzas binaran serĉadon kaj poste komparas la tutan etikedon. La nombro de branĉoj estas limigita de la valorintervalo de unu bajto, kaj la tempokosto kreskas lineare kun la longo de la serĉata ŝlosilo. Ĝisdatigo postulas rekonstrui la momentbildon; dum la ŝanĝo neceszas samtempe rezervi memoron por la nova kaj malnova indekso kaj por la konstru-bufro.
