## Meastachán ar fheidhmíocht

Ba é Apple M2 Max an comhshaol tástála. Rinneadh tástáil i bhfeidhm le socrú `bench` (leis an gceangal iomlán cnagtha chun barrfheabhsú a dhéanamh), agus bhí na comharthaí aitheanta cinntitheacha na mbealaí go léir comhsheasmhach.

- Beachta na samplaí bunaidh: 427563 B, beachta tar éis an chóidithe: 137305 B (cóimheas comhbhrúite 3.11 uair)
- Am tógála `build`: 33.29 ns/entry
- Am cuardaigh phointe `get`: 556.38 ns/op
- Am suímh `seek`: 678.30 ns/op
- Am turais shéimeantaigh `iter`: 35.10 ns/entry
- Bealach veicteora `common_prefix_len`: 21.62 ns/op
- Bealach scálach `common_prefix_len`: 151.20 ns/op (treas 6.99 uair)
