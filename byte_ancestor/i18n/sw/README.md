# Indeksi ya Kiambishi cha Baiti

`PrefixIndex` huunda nakala isiyobadilika kwa jedwali la urejeshaji na la usajili ambapo kusoma ni nyingi kuliko kuandika. Huweka matawi yanayofuatana kwenye vipindi vya kina vya mfululizo, huku njia za pamoja zikihifadhiwa mara moja tu. Utafiti hufuata njia moja tu ya ulinganishaji, haugawii kumbukumbu, wala hutegemei ukodishaji wa wahusika.

## Matumizi

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` hurejesha, kuanzia fupi hadi ndefu, idadi ya baiti za kiambishi pamoja na marejeo ya thamani. Urejeshaji huchuja kwanza vigezo vilivyopita wakati, kisha huchukua kipengele cha mwisho. Usajili huhifadhi vigezo vyote vinavyolingana. Kiambishi tupu hulingana na ufunguo wowote; kiambishi kinaporudiwa, thamani ya mwisho ndiyo inachukuliwa, na wasajili kadhaa wenye kiambishi kilekile lazima kwanza wawekwe kwenye makundi.

Wakati wa ujenzi, vipengele hupangwa kwa uthabiti kulingana na baiti, kisha vikigawanywa katika makundi kulingana na viambishi vya pamoja. Utafiti unapokutana na kina chenye tawi moja au kina kinachofunika baiti zote za mwanzo, hutambua mahali moja kwa moja; kwenye kina kingine hutumia utafutaji wa nusu, kisha hulinganisha lebo nzima. Idadi ya matawi inakabiliwa na kikomo cha thamani za baiti moja, na muda unaotumika huongezeka kwa kasi ya mstari kulingana na urefu wa ufunguo unaotafutwa. Sasisho huhitaji kujenga tena nakala; wakati wa kubadilisha, kumbukumbu lazima iwekwe kwa ajili ya fahirisi mpya na ya zamani pamoja na kumbukumbu ya kati ya ujenzi.
