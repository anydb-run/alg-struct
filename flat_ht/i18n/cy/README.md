# flat_ht

Llyfrgell tablhash gwellog ar gyfer profiant vector wedi'i bwrpasu at weithredwyr cysylltiad hash, cyfansymudiad hash a dad-ddyblygu mewn database, wedi'i weithredu mewn Rust ddiogel pur gyda thuech `no_std`. Gan ddefnyddio [fearless_simd](https://crates.io/crates/fearless_simd) i gyd-gydnabod 16 beiddyn rheolyddyn yn gyfoethlon, yn cyfuno sgrîp 7-bit a ffactor llwyth mwyaf o 87.5% i wella dwysedd cydymffurfiant cysgodydd.

## Nodweddion

- Grwpiau rheolyddyn vector 16 slot: mae `match_byte` yn hidlo beiddyn rheolyddyn yn gyfoethlon, mae un darlleniad linell cysgodydd yn canslo'r rhan fwyaf o brofiannon annilys
- `FlatMultiMap`: rhestr gyfategu rhes fewnosodol fewnol, ystadegau llwyth fesul llein hash gwahanol, ni ddigwydd ehangu anhynhwysedig oherwydd anghyfnewidiad allwedd ddiddefol, dychwelyd gwall clir os yw terfyn mynegai 32-bit yn cael ei orfwedu
- `FlatGroupTable`: darganu rhifau grŵp dwys parhaus ar gyfer cyfansymudiad hash a dad-ddyblygu, aros data allwedd mewn buffrau colofnneuol neu bŵl atgoffa allanol heb gopïo
- Dim gweithrediad `unsafe`, yn cefnogi `no_std` a `alloc`

## Arddangos Dull

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mapio gwerthoedd lluosog ochran adeiladu cysylltiad hash, yn cefnogi allweddau ddiddefol a rhesi gwerthoedd gwag.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Tabl rhifau grŵp parhaus ar gyfer cyfansymudiad hash a dad-ddyblygu.
  let key_li = ["alpha", "beta", "alpha", "gamma"];
  let mut distinct = Vec::new();
  let mut group_tab = FlatGroupTable::new(4);
  for &k in &key_li {
    let h = k.bytes().fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(b as u64));
    let (gid, inserted) = group_tab
      .find_or_insert(h, |id| distinct[id as usize] == k)
      .expect("find_or_insert");
    if inserted {
      distinct.push(k);
    }
    println!("key={k} gid={gid} inserted={inserted}");
  }
  assert_eq!(distinct, vec!["alpha", "beta", "gamma"]);
}
```

## Dulliad Rhyngwyneb

- `FlatMultiMap` a `ChainIter`: tablhash rhestr gyfategu rhes lluosogwerth a iteradydd rhain, yn darparu `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: tablhash rhif grŵp dwys, yn darparu `find`, `find_or_insert`, `clear`
- `match_byte`: ffwythiant cyd-gydnabod grŵp rheolyddyn vector 16 beiddyn
- `Error`: enum gwall gorwedd mynegai
