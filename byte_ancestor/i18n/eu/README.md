# Byte aurrerakoien indizea

`PrefixIndex` irakurketa ugari eta idazketa gutxiko bideztatze-taulak eta harpidetza-taulak direnentzat snapshot inmutableak eraikitzen ditu. Adar ondoanak nodo-tarte jarraian kokatzen ditu, eta bide partekatuen ez du bikoizten. Keta bide bakar batean egiten da, ez du memoria banatzen, eta ez da karaktere-ehukeraren menpe.

## Erabilera

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` aurrerakoien byte kopurua eta balioen erreferentziak itzultzen ditu, laburretik luzeera. Bideztaketan, desgideratu diren sarrerak lehen iragaten dira, eta gero azkenena hartzen da. Harpidetzek bat-etortze guztiak mantentzen dituzte. Aurrerakoia hutsak edozein tekla batzen du, aurrerakoia errepikatu bada azken balioa hartzen da, eta aurrerakoia bereko hainbat harpidedunek lehen talaka behar dute.

Eraikitzean, bytez ordenaketa egonkorra egiten da, eta gero aurrerakoia partekatuen arabera talakatzen da. Keta adar bakarreko edo lehen byte guztiak estaltzen dituen nodoa aurkitzen duenean zuzenean kokatzen da; beste nodoen kasuan bilaketa bikoitza erabiltzen da, eta gero etiketa osoa konparatzen da. Adar kopurua byte bakar baten balio-tarteak mugatzen du, eta denbora keta-teklen luzerarekin linealki hazten da. Eguneratzeko snapshota berregitu behar da, eta trantsizioan indize zaharra, berria eta eraikuntza-buferra aldi berean memoria erreserbatu behar da.
