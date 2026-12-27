# Indeks ng byte prefix

Ang `PrefixIndex` ay bumubuo ng isang immutable na snapshot para sa mga routing table at subscription table na mas madalas basahin kaysa isulat. Inilalagay nito ang magkakatabing branch sa magkakasunod na node interval, at isang beses lang iniimbak ang karaniwang path. Ang pag-query ay sumusunod sa iisang path para sa pagtutugma, hindi naglalaan ng memorya, at hindi umaasa sa character encoding.

## Paggamit

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

Ang `matching` ay nagbabalik ng bilang ng byte ng prefix at reference sa value, mula sa pinakamaikli hanggang sa pinakamahaba. Sa pag-route, sinasala muna ang mga expired na entry, pagkatapos ay kinukuha ang huling item. Sa subscription, pinapanatili ang lahat ng tumutugma. Ang walang prefix ay tumutugma sa anumang key; kung may paulit-ulit na prefix, kinukuha ang huling value; at kung maraming subscriber ang may parehong prefix, kailangan muna silang i-grupo.

Sa pagbuo, nagsasagawa muna ito ng stable na pag-sort ayon sa byte, pagkatapos ay nag-grupo ayon sa karaniwang prefix. Kapag nag-query, direktang tinutukoy ang lokasyon kapag nakatagpo ng iisang branch o node na sumasaklaw sa lahat ng unang byte; sa ibang node, gumagamit ng binary search, at pagkatapos ay ikinukumpara ang buong label. Ang bilang ng branch ay limitado ng saklaw ng isang byte, at ang oras ng pagproseso ay lumalaki nang linear ayon sa haba ng query key. Ang pag-update ay nangangailangan ng muling pagbuo ng snapshot; sa panahon ng pagpapalit, kailangang maglaan ng memorya para sa luma at bagong index, pati na rin sa buffer para sa pagbuo.
