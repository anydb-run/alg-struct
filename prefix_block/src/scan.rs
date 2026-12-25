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
/// Always call [`Block::start_scan`] or [`BlockRef::start_scan`] before calling `next_from`,
/// and re-initialize with `start_scan` if `next_from` returns an `Err`.
#[derive(Debug, Clone, Default)]
pub struct ScanState {
  initialized: bool,
  entry_idx: usize,
  entry_cnt: usize,
  next_off: usize,
  data_len: usize,
  key_buf: Vec<u8>,
}

#[inline]
fn init_scan(block: BlockRef<'_>, state: &mut ScanState) {
  state.initialized = true;
  state.entry_idx = 0;
  state.entry_cnt = block.len();
  state.next_off = 0;
  state.data_len = block.data.len();
  state.key_buf.clear();
}

#[inline]
fn invalidate_scan(state: &mut ScanState) {
  state.initialized = false;
  state.entry_idx = 0;
  state.entry_cnt = 0;
  state.next_off = 0;
  state.data_len = 0;
  state.key_buf.clear();
}

#[inline]
fn scan_next<'a, 's>(
  block: BlockRef<'a>,
  state: &'s mut ScanState,
) -> Result<Option<ScanEntry<'s>>, Error>
where
  'a: 's,
{
  if !state.initialized {
    return Err(Error::InvalidLayout);
  }
  if state.entry_cnt != block.len() || state.data_len != block.data.len() {
    invalidate_scan(state);
    return Err(Error::InvalidLayout);
  }
  if state.entry_idx >= state.entry_cnt {
    return Ok(None);
  }

  let interval = block.restart_interval() as usize;
  let group_idx = state.entry_idx / interval;
  let cur_off = state.next_off;
  let is_restart = state.entry_idx.is_multiple_of(interval);

  let Some(group_end) = block.group_end(group_idx) else {
    invalidate_scan(state);
    return Err(Error::InvalidLayout);
  };
  if is_restart && block.restarts.get(group_idx) != Some(cur_off) {
    invalidate_scan(state);
    return Err(Error::CorruptEntry);
  }

  let entry = match decode_entry(block.data, cur_off) {
    Ok(entry) => entry,
    Err(err) => {
      invalidate_scan(state);
      return Err(err);
    }
  };
  if is_restart {
    if entry.shared_len != 0 || entry.next_offset > group_end {
      invalidate_scan(state);
      return Err(Error::CorruptEntry);
    }
  } else if entry.next_offset > group_end || entry.shared_len > state.key_buf.len() {
    invalidate_scan(state);
    return Err(Error::CorruptEntry);
  }
  if state.entry_idx + 1 == state.entry_cnt && entry.next_offset != block.data.len() {
    invalidate_scan(state);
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
    init_scan(self.as_ref(), state);
  }

  /// Advances `state` by one entry in amortized `O(1)` without re-seeking restart points.
  #[inline]
  pub fn next_from<'a>(&'a self, state: &'a mut ScanState) -> Result<Option<ScanEntry<'a>>, Error> {
    scan_next(self.as_ref(), state)
  }
}

impl<'a> BlockRef<'a> {
  /// Initializes `state` at entry `0` for `O(1)` sequential scanning via [`Self::next_from`].
  #[inline]
  pub fn start_scan(&self, state: &mut ScanState) {
    init_scan(*self, state);
  }

  /// Advances `state` by one entry in amortized `O(1)` without re-seeking restart points.
  #[inline]
  pub fn next_from<'s>(&'s self, state: &'s mut ScanState) -> Result<Option<ScanEntry<'s>>, Error> {
    scan_next(*self, state)
  }
}
