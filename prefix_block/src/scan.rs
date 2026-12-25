//! Lifetime-free sequential scan cursor advancing across prefix-compressed entries in `O(1)`.

use alloc::vec::Vec;

use crate::{
  error::Error,
  view::{Block, BlockRef, decode_entry},
};

/// Borrowed `(key, val)` pair yielded by sequential [`Block::next_from`] / [`BlockRef::next_from`].
pub type ScanEntry<'a> = (&'a [u8], &'a [u8]);

/// Separable sequential scan state for [`Block::next_from`] and [`BlockRef::next_from`].
///
/// Holds no lifetime reference into the block, allowing callers to pair a decoded block
/// and its cursor state inside one struct while advancing sequentially without re-seeking.
#[derive(Debug, Clone, Default)]
pub struct ScanState {
  entry_idx: usize,
  entry_cnt: usize,
  next_off: usize,
  data_len: usize,
  key_buf: Vec<u8>,
}

#[inline]
fn init_scan(data_len: usize, entry_cnt: usize, state: &mut ScanState) {
  state.entry_idx = 0;
  state.entry_cnt = entry_cnt;
  state.next_off = 0;
  state.data_len = data_len;
  state.key_buf.clear();
}

#[inline]
fn scan_next<'a>(
  data: &'a [u8],
  entry_n: usize,
  restart_interval: usize,
  state: &'a mut ScanState,
) -> Result<Option<ScanEntry<'a>>, Error> {
  if state.entry_idx >= state.entry_cnt {
    return Ok(None);
  }
  if state.entry_cnt != entry_n || state.data_len > data.len() {
    return Err(Error::Truncated);
  }
  let slice = &data[..state.data_len];
  let entry = decode_entry(slice, state.next_off)?;
  if entry.shared_len > state.key_buf.len() {
    return Err(Error::CorruptEntry);
  }
  if (state.entry_idx == 0 || state.entry_idx.is_multiple_of(restart_interval.max(1)))
    && entry.shared_len != 0
  {
    return Err(Error::CorruptEntry);
  }
  state.key_buf.truncate(entry.shared_len);
  state.key_buf.extend_from_slice(entry.suffix);
  state.next_off = entry.next_offset;
  state.entry_idx += 1;
  Ok(Some((state.key_buf.as_slice(), entry.val)))
}

impl Block {
  /// Initializes `state` at entry `0` for `O(1)` sequential scanning via [`Self::next_from`].
  #[inline]
  pub fn start_scan(&self, state: &mut ScanState) {
    init_scan(self.data_slice().len(), self.len(), state);
  }

  /// Advances `state` by one entry in amortized `O(1)` without re-seeking restart points.
  #[inline]
  pub fn next_from<'a>(&'a self, state: &'a mut ScanState) -> Result<Option<ScanEntry<'a>>, Error> {
    scan_next(
      self.data_slice(),
      self.len(),
      self.restart_interval() as usize,
      state,
    )
  }
}

impl<'a> BlockRef<'a> {
  /// Initializes `state` at entry `0` for `O(1)` sequential scanning via [`Self::next_from`].
  #[inline]
  pub fn start_scan(&self, state: &mut ScanState) {
    init_scan(self.data.len(), self.len(), state);
  }

  /// Advances `state` by one entry in amortized `O(1)` without re-seeking restart points.
  #[inline]
  pub fn next_from<'s>(&'s self, state: &'s mut ScanState) -> Result<Option<ScanEntry<'s>>, Error> {
    scan_next(
      self.data,
      self.len(),
      self.restart_interval() as usize,
      state,
    )
  }
}
