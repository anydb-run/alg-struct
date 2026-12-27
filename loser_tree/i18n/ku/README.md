# loser_tree

Pirtûkxaneyeke dara têkçûyî ya rêzefîlma rastxet, ji bo kompresyona yekbûyî ya motorên depokirinê û rêzkirina derveyî ya daneygehê, bi Rusta paqij û ewle hatiye pêkanîn û piştgirî dide `no_std`, sifir girêdayîbûnên derveyî.

Li gorî pileya duqatî ya kevneşopî, ku her derxistinê ji pileyê heta du qat logarîtmaya duqatî berawirdkirinan dixwaze, dara têkçûyî hejmara berawirdkirinan a her gavê dixe ser `ceil(log2(k))` û dema mifteyên wekhev bin, li gorî hejmara herikînê bi rêza zêdeyî serkeftî diyar dike; bi xwezayî bi pêşîniya astên LSM û yekbûna stabîl a SQL re lihevhatî ye.

## Taybetmendî

- Rêzkirina rêzefîlma rastxet û berdewam: tenê yek rêzefîlma indeksên dara têkçûyî ya bi mezinahiya qata duyan diparêze, herikîna cacheê pir baş e
- Semantîka serkeftina stabîl: di rewşên mifteyên wekhev de, herikîna têketinê ya bi hejmara kêmtir her tim pêşî tê derxistin
- Cîguhertina bê kopîkirina zêde: `replace_winner` di yek gera vegerandinê de hem derxistinê ji pileyê hem jî tijekirina cihê vala pêk tîne
- Sifir `unsafe` û sifir girêdayîbûn, piştgirî dide `no_std` bi `alloc` re

## Nîşandana bikaranînê

```rust
use loser_tree::LoserTree;

fn main() {
  let mut run_li = [
    vec![1u64, 4, 7, 10].into_iter(),
    vec![2u64, 4, 8, 12].into_iter(),
    vec![0u64, 3, 7, 9].into_iter(),
  ];
  let head_li = run_li.iter_mut().map(|r| r.next()).collect();
  let mut tree = LoserTree::with_ord(head_li);

  let mut merged = Vec::new();
  while let Some((stream_idx, _)) = tree.peek_winner() {
    let next = run_li[stream_idx].next();
    let (idx, val) = tree.replace_winner(next).expect("winner");
    merged.push((val, idx));
  }
  println!("merged={merged:?}");
}
```

## Şîroveya navgînên APIyê

- `LoserTree::with_ord`: li ser bingeha `Ord` dara têkçûyî ya herî biçûk ava dike
- `LoserTree::new`: li ser bingeha fonksiyona berawirdkirina kesane dara têkçûyî ava dike
- `peek_winner`, `replace_winner`, `pop_winner`: serkeftiyê niha temaşe dike, wê diguherîne û jê derdixe
- `stream_len`, `is_empty`: hejmara herikînên têketinê û rewşa valabûna wan dipirse
