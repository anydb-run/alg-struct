# flat_ht

Leabharlann clàr hash sgaoilte le sgrùdadh beacaireil airson operadairean co-cheangal hash, cuimeachadh hash is glanadh dhàmh ann am bho-dhàta; cruthachadh Rust sàbhailte glan le taic `no_std`. Le taic [fearless_simd](https://crates.io/crates/fearless_simd), a' freagairt 16 bhiotag smàiridh gu parallel aig aon àm, còmhla ri mheur-fhos 7-bit is factar càrrag as motha de 87.5% gus dùmhlachd buaidh cachaidh a mheudachadh.

## Feartan

- Buidheann smàiridh beacaireil le 16 slat: bidh `match_byte` a' cull bhiotagan smàiridh gu parallel, agus le aon leughadh loidhne cachaidh gheibhear a-mach a' mhòr-chuid de sgrùdaidhean neo-dhligheach
- `FlatMultiMap`: còisean loidhne slat a-staigh, a' tomhas càrrag a-rèir slata hash eadar-dhealaichte, cha bheil sùbaillean dhathan dùblachadh a' toirt air leudachadh gun adhbhar, a' cur air ais mearachd soilleir nuair a dh'fhalbhas thar na crìche in-neo 32-bit
- `FlatGroupTable`: a' sònrachadh àireamhan buidhinn leantainneach dùmhlachte airson cuimeachadh hash is glanadh dhàmh, bidh dàta dhathan a' fuireach ann am buafothan colbhach taobh a-muigh no taigheachan cuimhne gun a bhith a' cothladh
- Cruthachadh gun `unsafe` sam bith, a' gabhail taic ris `no_std` còmhla ri `alloc`

## Sealladh cleachdais

```rust
use flat_ht::{FlatGroupTable, FlatMultiMap};

fn main() {
  // Mìr-iomairt ioma-luach air taobh togail co-cheangal hash, le taic airson dhathan dùblachadh is sreathan falamh.
  let mut join_map = FlatMultiMap::new(4);
  join_map
    .push_many(&[Some(101), None, Some(202), Some(101)])
    .expect("push_many");
  let hits: Vec<u32> = join_map.probe(101).collect();
  assert_eq!(hits, vec![3, 0]);

  // Clàr àireamhan buidhinn leantainneach airson cuimeachadh hash is glanadh dhàmh.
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

## Mìnichean eadar-aghaidh

- `FlatMultiMap` is `ChainIter`: clàr loidhne slat ioma-luach is eadar-ghluasadair slat, a' toirt seachad `push_many`, `lookup`, `probe`, `probe_batch`, `clear`, `release`
- `FlatGroupTable`: clàr àireamhan buidhinn dùmhlachte, a' toirt seachad `find`, `find_or_insert`, `clear`
- `match_byte`: gnìomh freagairt beacaireil airson buidheann smàiridh 16 bhiotag
- `Error`: enum mearachd airson taobh a-muigh crìche in-neo
