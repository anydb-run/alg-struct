# Byte Prefix Index

`PrefixIndex` builds immutable snapshots for read-heavy, write-light routing and subscription tables. It places adjacent branches in contiguous node intervals and stores shared paths only once. Queries match along a single path, allocate no memory, and do not depend on character encoding.

## Usage

```rust
use byte_ancestor::PrefixIndex;

fn main() {
  let index: PrefixIndex<_> = [("", 0), ("db/", 1), ("db/a", 2)].into_iter().collect();
  assert_eq!(index.matching(b"db/abc").last(), Some((4, &2)));
  assert_eq!(index.matching(b"db/abc").count(), 3);
}
```

`matching` returns prefix byte lengths and value references from shortest to longest. Routing first filters out invalidated entries, then selects the last one. Subscriptions retain all matches. An empty prefix matches any key; duplicate prefixes take the last value; and multiple subscribers sharing the same prefix must be grouped first.

On construction, entries are stably sorted by byte, then grouped by common prefix. A query that hits a single-branch node or one covering all first bytes resolves directly; other nodes use binary search followed by full-label comparison. Branch count is bounded by the single-byte value range, and lookup time grows linearly with query key length. Updates require rebuilding the snapshot, and during the transition, memory must be reserved for the old index, new index, and build buffer simultaneously.
