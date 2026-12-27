# Tavuetuliitteen indeksi

`PrefixIndex` rakentaa muuttumattomia tilannekuvia reititys- ja tilaustaulukoille, joissa lukuja on enemmän kuin kirjoituksia. Se sijoittaa vierekkäiset haarat peräkkäisiksi solmuväleiksi ja tallentaa yhteiset polut vain kerran. Haku osuu yhtä polkua pitkin eikä varaa muistia eikä ole riippuvainen merkkikoodauksesta.

## Käyttö

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` palauttaa etuliitteiden tavumäärät ja viittaukset arvoihin lyhyestä pitkään. Reititys suodattaa ensin vanhentuneet merkinnät ja ottaa sitten viimeisen. Tilaus säilyttää kaikki osumat. Tyhjä etuliite osuu mihin tahansa avaimeen, toistuvasta etuliitteestä otetaan viimeinen arvo, ja saman etuliitteen useat tilaajat on ryhmiteltävä ensin.

Rakennettaessa lajitellaan stabiilisti tavujen mukaan ja ryhmitellään sitten yhteisten etuliitteiden mukaan. Haku paikantaa suoraan, kun solmussa on yksi haara tai se kattaa kaikki ensimmäiset tavut; muissa solmuissa käytetään binäärihakua ja verrataan sitten koko tunnusta. Haarojen määrää rajoittaa yhden tavun arvoalue, ja aika kasvaa lineaarisesti hakukohdisteen pituuden mukana. Päivitys vaatii tilannekuvan uudelleenrakentamisen, ja vaihdon aikana on varattava muistia yhtä aikaa uudelle ja vanhalle indeksille sekä rakennuspuskurille.
