## Nirxandina performansê

Dora nirxandinê Apple M2 Max e; bi pelçîka konfigurasyonê ya `bench` (dema lînkandina temam çalak be, optimîzasyon tê kirin) pîvan hatin kirin, û hemû rêç bi kontrolkirina fingerprint-a encamên diyarker wekhev hatin piştrastkirin.

- Cihê dagirtî: 6.48 bits/entry (li gorî hejmarên tam ên orîjînal ên 64-bitî, bi nêzîkî 9.88 caran kêmtir)
- Kodkirina vektorî ya `from_sorted`: 2.41 ns/item
- Kodkirina skaler a `from_sorted`: 2.41 ns/item
- Xwendina rasthatî ya yek-xalî ya `get`: 17.73 ns/op
- Xwendina komî ya `get_batch`: 20.00 ns/op
- Lêgerîna paşî ya `next_geq`: 50.11 ns/op
- Iterasyona rêzî ya `iter`: 1.51 ns/item
