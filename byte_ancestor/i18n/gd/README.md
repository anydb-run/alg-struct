# Clàr-innse ro-làimh bhìtean

`PrefixIndex` a' cruthachadh snàithlean neo-atharraichte airson clàran-rathaid agus clàran fo-sgrìobhaidh aig a bheil barrachd leughaidhean na sgrìobhaidhean. Cuiridh e earrannan còmhla ann an raointean nod leantainneach, agus cha tèid ach aon leth-bhreac den t-slighe choitcheann a stòradh. Bidh ceistean a' co-fhreagairt ri slighe aon-ghreim gun chuimhne a bhith air a leithid agus gun eisimeileachd air còdachadh charactaran.

## Cleachdadh

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

Tha `matching` a' tilleadh, bho na fheadhainn as giorra gu na fheadhainn as fhaide, meud bhìtean nam ro-làimhean agus iomraidhean air na luachan. Bidh an rathad an toiseach a' sgaoileadh a-steach a' mhionaid neo-dhligheach, agus an uair sin a' gabhail an earragaidh mu dheireadh. Cumaidh fo-sgrìobhaidhean a h-uile co-fhreagairt. Co-fhreagraidh ro-làimh falamh ri iuchair sam bith; ma thèid ro-làimh ath-aithris, thèid an luach mu dheireadh a ghabhail, agus feumar iomadh neach-fo-sgrìobhaidh leis an aon ro-làimh a bhuidheannachadh an toiseach.

Nuair a thèid a thogail, thèid a rangachadh gu seasmhach a rèir bhìtean, agus an uair sin a bhuidheannachadh a rèir ro-làimhean coitcheann. Ma thachras ceist ri nod aig a bheil dìreach aon earrann no a chòmhdachas a h-uile bìte toiseachaidh, thèid a shuidheachadh gu dìreach; airson nodan eile, thèid lorg dà-earrann a chleachdadh, agus an uair sin thèid an leubail iomlan a choimeas. Tha àireamh nan earrannan air a cuingealachadh le raon luachan aon bhìte, agus bidh an ùine a thèid a chaitheamh a' fàs gu loidhneach le fad iuchair na ceiste. Feumar an snàithlean ath-thogail airson ùrachaidhean; rè an eadar-ghluasaid, feumar cuimhneachan a chumail airson an t-seann chlàr-innse, an clàr-innse ùr, agus a' bhùfair togail aig an aon àm.
