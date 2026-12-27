# Innéacs Réimíse Byteanna

Cruthaíonn `PrefixIndex` snás neamhathraitheach do tháblaí rúta agus do tháblaí foinschlón a léitear go minic agus a scríobhtar go hannamh. Cuirtear gaileanna comharsanacha i mbaile nód comhleanúnach, agus ní choinnítear ach aon leagan amháin de bhealach comhchoiteann. Meaitseálann cuardach ar bhéal amháin, gan chuimhne a leithdháileadh, gan brath ar chódú carachtar.

## Úsáid

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

Thugann `matching` ar ais, ón gceann is giorra go dtí an ceann is faide, líon byteanna gach réimíse agus tagairt don luach. Scaoileann an rúta isteach neamhbhalbhair ar dtús, ansin roghnaíonn sé an t-iontráil dheireanach. Coinníonn an foinschlóin gach meaitseáil. Meaitseálann réimís folamh aon eochair; má athfheiceann réimís, roghnaítear an luach deireanach, agus caithfear foinsclóin iolra leis an réimís chéanna a ghrúpáil ar dtús.

Le linn an tógála, déantar ordú cobhsaí de réir byteanna, agus ansin déantar grúpáil de réir réimíse chomhchoitinn. Nuair a bhuaileann cuardach le nód a bhfuil gaol amháin aige nó a chlúdaíonn gach byte tosaigh, aimsítear an suíomh go díreach; i gcás nód eile, úsáidtear cuardach dhépháirteach agus déantar comparáid ar an lipéad iomlán. Tá líon na n-gael teoranta ag raon luachanna aon bheart byte, agus fásann an t-am go líneach le fad eochair an chuardaigh. Chun nuashonrú a dhéanamh, caithfear an snás a aththógáil; le linn an t-athraithe, caithfear cuimhne a choinneáil ar fáil don innéacs sean, don innéacs nua agus don bhufair tógála ar an am céanna.
