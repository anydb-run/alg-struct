# Indeksi i parafikseve të byte-ave

`PrefixIndex` ndërton pamje të pandryshueshme për tabelat e rrugëzimit dhe të abonimeve, ku leximet mbizotërojnë mbi shkrimet. Ai vendos degët fqinje në intervale të vazhdueshme nyjesh dhe ruajt vetëm një kopje të rrugës së përbashkët. Kërkimi përputhet përgjatë një rruge të vetme, pa alokuar memorie dhe pa u mbështetur në kodimin e karaktereve.

## Përdorimi

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` kthen, nga më i shkurtri te më i gjati, numrin e byte-ave të parafiksit dhe referencën e vlerës. Rrugëzimi i filtron fillimisht hyrjet e pavlefshme dhe më pas merr elementin e fundit. Abonimet i ruajnë të gjitha përputhjet. Një parafiks bosh përputhet me çdo çelës; kur parafikset përsëriten, merret vlera e fundit, ndërsa abonentët e shumtë me të njëjtin parafiks duhet të grupohen paraprakisht.

Gjatë ndërtimit, elementet renditen në mënyrë të qëndrueshme sipas byte-ave dhe më pas grupohen sipas parafikseve të përbashkëta. Kur kërkimi has një nyje me vetëm një degë ose një nyje që mbulon të gjitha byte-t e fillimit, lokalizon drejtpërdrejt; në nyjet e tjera përdoret kërkimi binar dhe më pas krahasohet e gjithë etiketa. Numri i degëve kufizohet nga diapazoni i vlerave të një byte-u, ndërsa koha e nevojitje rritet linearisht me gjatësinë e çelësit të kërkimit. Përditësimet kërkojnë rindërtimin e pamjes; gjatë kalimit duhet të rezervohet memorie njëkohësisht për indeksin e vjetër, atë të ri dhe tamponin e ndërtimit.
