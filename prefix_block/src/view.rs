//! Zero-copy borrowed block view and bidirectional cursor.

use alloc::{boxed::Box, vec::Vec};
use core::{cmp::Ordering, fmt};

use eliasfano::{EliasFano, EliasFanoRef};

use crate::{
  FLAG_U16_RESTARTS, FOOTER_LEN, MAGIC, VERSION, error::Error, simd::common_prefix_len,
  varint::decode_u32,
};

pub(crate) struct Entry<'a> {
  pub(crate) shared_len: usize,
  pub(crate) suffix: &'a [u8],
  pub(crate) val: &'a [u8],
  pub(crate) next_offset: usize,
}

#[inline]
pub(crate) fn decode_entry(data: &[u8], offset: usize) -> Result<Entry<'_>, Error> {
  let rem = data.get(offset..).ok_or(Error::CorruptEntry)?;
  let (shared_len, c1) = decode_u32(rem)?;
  let rem = &rem[c1..];
  let (suffix_len, c2) = decode_u32(rem)?;
  let rem = &rem[c2..];
  let (val_len, c3) = decode_u32(rem)?;
  let header_len = c1
    .checked_add(c2)
    .and_then(|n| n.checked_add(c3))
    .ok_or(Error::CorruptEntry)?;
  let payload_start = offset.checked_add(header_len).ok_or(Error::CorruptEntry)?;
  let val_start = payload_start
    .checked_add(suffix_len)
    .ok_or(Error::CorruptEntry)?;
  let next_offset = val_start.checked_add(val_len).ok_or(Error::CorruptEntry)?;
  if next_offset > data.len() {
    return Err(Error::CorruptEntry);
  }
  Ok(Entry {
    shared_len,
    suffix: &data[payload_start..val_start],
    val: &data[val_start..next_offset],
    next_offset,
  })
}

#[inline]
fn read_u16_le(buf: &[u8], offset: usize) -> u16 {
  u16::from_le_bytes([buf[offset], buf[offset + 1]])
}

#[inline]
fn read_u32_le(buf: &[u8], offset: usize) -> u32 {
  u32::from_le_bytes([
    buf[offset],
    buf[offset + 1],
    buf[offset + 2],
    buf[offset + 3],
  ])
}

#[derive(Clone, Copy)]
enum RestartTable<'a> {
  U16(&'a [u8]),
  Ef(EliasFanoRef<'a>),
}

impl<'a> RestartTable<'a> {
  #[inline]
  fn len(self) -> usize {
    match self {
      Self::U16(bytes) => bytes.len() / 2,
      Self::Ef(ef) => ef.len(),
    }
  }

  #[inline]
  fn get(self, idx: usize) -> Option<usize> {
    match self {
      Self::U16(bytes) => {
        let off = idx.checked_mul(2)?;
        let slice = bytes.get(off..off + 2)?;
        Some(u16::from_le_bytes([slice[0], slice[1]]) as usize)
      }
      Self::Ef(ef) => ef.get(idx).map(|v| v as usize),
    }
  }
}

/// Owned immutable prefix-compressed block validated once at construction.
#[derive(Clone)]
pub struct Block {
  raw: Box<[u8]>,
  data_len: usize,
  restart_end: usize,
  ef_restarts: Option<EliasFano>,
  restart_interval: u16,
  entry_n: u32,
}

impl fmt::Debug for Block {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Block")
      .field("len", &self.entry_n)
      .field("restart_interval", &self.restart_interval)
      .field("data_len", &self.data_len)
      .finish()
  }
}

impl Block {
  /// Strictly validates the footer and restart index once, owning `raw` with zero copy.
  pub fn from_bytes(raw: Box<[u8]>) -> Result<Self, Error> {
    let view = BlockRef::from_bytes(&raw)?;
    let data_len = view.data.len();
    let restart_interval = view.restart_interval;
    let entry_n = view.entry_n;
    let ef_restarts = match view.restarts {
      RestartTable::U16(_) => None,
      RestartTable::Ef(ef) => Some(EliasFano::from(ef)),
    };
    let restart_end = raw.len() - FOOTER_LEN;
    Ok(Self {
      raw,
      data_len,
      restart_end,
      ef_restarts,
      restart_interval,
      entry_n,
    })
  }

  /// Borrows a zero-revalidation [`BlockRef`] backed by this owned block.
  #[inline]
  pub fn as_ref(&self) -> BlockRef<'_> {
    let restarts = match &self.ef_restarts {
      Some(ef) => RestartTable::Ef(ef.as_ref()),
      None => RestartTable::U16(&self.raw[self.data_len..self.restart_end]),
    };
    BlockRef {
      data: &self.raw[..self.data_len],
      restarts,
      restart_interval: self.restart_interval,
      entry_n: self.entry_n,
    }
  }

  /// Returns the raw serialized block bytes.
  #[inline]
  pub fn as_bytes(&self) -> &[u8] {
    &self.raw
  }

  #[inline]
  pub(crate) fn data_slice(&self) -> &[u8] {
    &self.raw[..self.data_len]
  }

  /// Returns the number of entries in the block.
  #[inline]
  pub const fn len(&self) -> usize {
    self.entry_n as usize
  }

  /// Returns `true` if the block contains no entries.
  #[inline]
  pub const fn is_empty(&self) -> bool {
    self.entry_n == 0
  }

  /// Returns the configured restart interval.
  #[inline]
  pub const fn restart_interval(&self) -> u16 {
    self.restart_interval
  }

  /// Looks up `key` without re-validating the footer or restart index.
  #[inline]
  pub fn get(&self, key: &[u8]) -> Option<&[u8]> {
    self.as_ref().get(key)
  }

  /// Returns the value slice of the first entry whose key is `>= key` without heap allocation.
  #[inline]
  pub fn lower_bound(&self, key: &[u8]) -> Option<&[u8]> {
    self.as_ref().lower_bound(key)
  }

  /// Returns a cursor positioned at the first entry.
  #[inline]
  pub fn iter(&self) -> Cursor<'_> {
    self.as_ref().iter()
  }

  /// Returns a cursor positioned at the first entry whose key is `>= target`.
  #[inline]
  pub fn seek(&self, target: &[u8]) -> Cursor<'_> {
    self.as_ref().seek(target)
  }
}

/// Zero-copy borrowed view directly over serialized prefix-block bytes.
#[derive(Clone, Copy)]
pub struct BlockRef<'a> {
  pub(crate) data: &'a [u8],
  restarts: RestartTable<'a>,
  restart_interval: u16,
  entry_n: u32,
}

impl fmt::Debug for BlockRef<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("BlockRef")
      .field("len", &self.entry_n)
      .field("restart_interval", &self.restart_interval)
      .field("data_len", &self.data.len())
      .finish()
  }
}

impl<'a> BlockRef<'a> {
  /// Strictly validates the footer and restart index, returning a zero-copy view.
  pub fn from_bytes(buf: &'a [u8]) -> Result<Self, Error> {
    if buf.len() < FOOTER_LEN {
      return Err(Error::Truncated);
    }
    let body_end = buf.len() - FOOTER_LEN;
    let body = &buf[..body_end];
    let footer = &buf[body_end..];

    if footer[0..4] != MAGIC {
      return Err(Error::InvalidFormat);
    }
    let version = read_u16_le(footer, 4);
    if version != VERSION {
      return Err(Error::InvalidFormat);
    }
    let restart_interval = read_u16_le(footer, 6);
    if restart_interval == 0 {
      return Err(Error::InvalidLayout);
    }
    let entry_n = read_u32_le(footer, 8);
    let data_len = read_u32_le(footer, 12) as usize;
    let r_len = read_u32_le(footer, 16) as usize;
    let flags = read_u32_le(footer, 20);
    if flags != 0 && flags != FLAG_U16_RESTARTS {
      return Err(Error::InvalidFormat);
    }

    let expected_body = data_len.checked_add(r_len).ok_or(Error::InvalidLayout)?;
    if body.len() < expected_body {
      return Err(Error::Truncated);
    }
    if body.len() != expected_body {
      return Err(Error::InvalidLayout);
    }

    let data = &body[..data_len];
    let r_buf = &body[data_len..];
    let restarts = if flags == FLAG_U16_RESTARTS {
      if !r_len.is_multiple_of(2) {
        return Err(Error::InvalidLayout);
      }
      RestartTable::U16(r_buf)
    } else {
      let ef = EliasFanoRef::from_bytes(r_buf).map_err(|_| Error::InvalidLayout)?;
      RestartTable::Ef(ef)
    };

    if entry_n == 0 {
      if data_len != 0 || restarts.len() != 0 {
        return Err(Error::InvalidLayout);
      }
      return Ok(Self {
        data,
        restarts,
        restart_interval,
        entry_n,
      });
    }

    if data_len == 0 {
      return Err(Error::InvalidLayout);
    }
    let expected_restart = (entry_n as usize).div_ceil(restart_interval as usize);
    if restarts.len() != expected_restart {
      return Err(Error::InvalidLayout);
    }

    let mut prev_off: Option<usize> = None;
    for idx in 0..restarts.len() {
      let off = restarts.get(idx).ok_or(Error::InvalidLayout)?;
      match prev_off {
        None => {
          if off != 0 {
            return Err(Error::InvalidLayout);
          }
        }
        Some(prev) => {
          if off <= prev {
            return Err(Error::InvalidLayout);
          }
        }
      }
      if off >= data_len {
        return Err(Error::InvalidLayout);
      }
      // Every restart entry must begin with canonical shared_len == 0.
      if data[off] != 0 {
        return Err(Error::InvalidLayout);
      }
      prev_off = Some(off);
    }

    Ok(Self {
      data,
      restarts,
      restart_interval,
      entry_n,
    })
  }

  /// Returns the number of entries in the block.
  #[inline]
  pub fn len(&self) -> usize {
    self.entry_n as usize
  }

  /// Returns `true` if the block contains no entries.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.entry_n == 0
  }

  /// Returns the configured restart interval.
  #[inline]
  pub fn restart_interval(&self) -> u16 {
    self.restart_interval
  }

  #[inline]
  fn group_end(&self, restart_idx: usize) -> Option<usize> {
    if restart_idx + 1 < self.restarts.len() {
      self.restarts.get(restart_idx + 1)
    } else {
      Some(self.data.len())
    }
  }

  /// Looks up `key` without heap allocation, returning a borrowed value slice on exact match.
  pub fn get(&self, key: &[u8]) -> Option<&'a [u8]> {
    if self.entry_n == 0 {
      return None;
    }

    let restart_n = self.restarts.len();
    let mut lo = 0usize;
    let mut hi = restart_n;
    let mut best_restart: Option<(usize, usize, usize, usize)> = None;

    // Binary search restart entries to find the last restart key strictly less than `key`.
    while lo < hi {
      let mid = lo + (hi - lo) / 2;
      let off = self.restarts.get(mid)?;
      let entry = decode_entry(self.data, off).ok()?;
      if entry.shared_len != 0 {
        return None;
      }
      let lcp = common_prefix_len(entry.suffix, key);
      let ord = if lcp == entry.suffix.len() && lcp == key.len() {
        Ordering::Equal
      } else if lcp == entry.suffix.len() {
        Ordering::Less
      } else if lcp == key.len() {
        Ordering::Greater
      } else {
        entry.suffix[lcp].cmp(&key[lcp])
      };
      match ord {
        Ordering::Equal => return Some(entry.val),
        Ordering::Less => {
          best_restart = Some((mid, entry.next_offset, entry.suffix.len(), lcp));
          lo = mid + 1;
        }
        Ordering::Greater => {
          hi = mid;
        }
      }
    }

    let (group_idx, mut pos, mut prev_len, mut lcp) = best_restart?;
    let group_end = self.group_end(group_idx)?;
    let max_step = (self.restart_interval as usize).saturating_sub(1);
    let group_rem =
      (self.entry_n as usize).saturating_sub(group_idx * (self.restart_interval as usize) + 1);
    let step_limit = max_step.min(group_rem);

    for _ in 0..step_limit {
      if pos >= group_end {
        return None;
      }
      let entry = decode_entry(self.data, pos).ok()?;
      if entry.next_offset > group_end || entry.shared_len > prev_len {
        return None;
      }
      pos = entry.next_offset;
      prev_len = entry.shared_len.checked_add(entry.suffix.len())?;

      match entry.shared_len.cmp(&lcp) {
        Ordering::Greater => {
          // Entry matches `prev_key` at the diverging byte `lcp`, so it stays `< key`.
        }
        Ordering::Equal => {
          let delta = common_prefix_len(entry.suffix, &key[lcp..]);
          let new_lcp = lcp + delta;
          if delta == entry.suffix.len() && new_lcp == key.len() {
            return Some(entry.val);
          } else if delta == entry.suffix.len() {
            lcp = new_lcp;
          } else if new_lcp == key.len() {
            return None;
          } else if entry.suffix[delta] < key[new_lcp] {
            lcp = new_lcp;
          } else {
            return None;
          }
        }
        Ordering::Less => {
          // In a strictly sorted block, diverging before `lcp` implies entry > key.
          return None;
        }
      }
    }
    None
  }

  /// Returns the value slice of the first entry whose key is `>= key` without heap allocation.
  pub fn lower_bound(&self, key: &[u8]) -> Option<&'a [u8]> {
    if self.entry_n == 0 {
      return None;
    }

    let restart_n = self.restarts.len();
    let mut lo = 0usize;
    let mut hi = restart_n;
    let mut best_restart: Option<(usize, usize, usize, usize)> = None;

    while lo < hi {
      let mid = lo + (hi - lo) / 2;
      let off = self.restarts.get(mid)?;
      let entry = decode_entry(self.data, off).ok()?;
      if entry.shared_len != 0 {
        return None;
      }
      let lcp = common_prefix_len(entry.suffix, key);
      let ord = if lcp == entry.suffix.len() && lcp == key.len() {
        Ordering::Equal
      } else if lcp == entry.suffix.len() {
        Ordering::Less
      } else if lcp == key.len() {
        Ordering::Greater
      } else {
        entry.suffix[lcp].cmp(&key[lcp])
      };
      match ord {
        Ordering::Equal => return Some(entry.val),
        Ordering::Less => {
          best_restart = Some((mid, entry.next_offset, entry.suffix.len(), lcp));
          lo = mid + 1;
        }
        Ordering::Greater => {
          hi = mid;
        }
      }
    }

    let Some((group_idx, mut pos, mut prev_len, mut lcp)) = best_restart else {
      let off = self.restarts.get(0)?;
      return decode_entry(self.data, off).ok().map(|e| e.val);
    };

    let group_end = self.group_end(group_idx)?;
    let max_step = (self.restart_interval as usize).saturating_sub(1);
    let group_rem =
      (self.entry_n as usize).saturating_sub(group_idx * (self.restart_interval as usize) + 1);
    let step_limit = max_step.min(group_rem);

    for _ in 0..step_limit {
      if pos >= group_end {
        break;
      }
      let entry = decode_entry(self.data, pos).ok()?;
      if entry.next_offset > group_end || entry.shared_len > prev_len {
        return None;
      }
      pos = entry.next_offset;
      prev_len = entry.shared_len.checked_add(entry.suffix.len())?;

      match entry.shared_len.cmp(&lcp) {
        Ordering::Greater => {}
        Ordering::Equal => {
          let delta = common_prefix_len(entry.suffix, &key[lcp..]);
          let new_lcp = lcp + delta;
          if delta == entry.suffix.len() && new_lcp == key.len() {
            return Some(entry.val);
          } else if delta == entry.suffix.len() {
            lcp = new_lcp;
          } else if new_lcp == key.len() || entry.suffix[delta] > key[new_lcp] {
            return Some(entry.val);
          } else {
            lcp = new_lcp;
          }
        }
        Ordering::Less => return Some(entry.val),
      }
    }

    if group_idx + 1 < restart_n {
      let off = self.restarts.get(group_idx + 1)?;
      return decode_entry(self.data, off).ok().map(|e| e.val);
    }
    None
  }

  /// Returns a cursor positioned at the first entry, or invalid if the block is empty.
  pub fn iter(&self) -> Cursor<'a> {
    let mut cursor = Cursor::new_invalid(*self);
    cursor.seek_to_first();
    cursor
  }

  /// Returns a cursor positioned at the first entry whose key is `>= target`.
  pub fn seek(&self, target: &[u8]) -> Cursor<'a> {
    let mut cursor = Cursor::new_invalid(*self);
    if self.entry_n == 0 {
      return cursor;
    }

    let mut lo = 0usize;
    let mut hi = self.restarts.len();
    while lo < hi {
      let mid = lo + (hi - lo) / 2;
      let Some(off) = self.restarts.get(mid) else {
        return cursor;
      };
      let Ok(entry) = decode_entry(self.data, off) else {
        return cursor;
      };
      if entry.shared_len != 0 {
        return cursor;
      }
      match entry.suffix.cmp(target) {
        Ordering::Equal => {
          cursor.set_from_restart(mid, off, entry);
          return cursor;
        }
        Ordering::Less => lo = mid + 1,
        Ordering::Greater => hi = mid,
      }
    }

    let start_restart = lo.saturating_sub(1);
    if !cursor.load_restart(start_restart) {
      return cursor;
    }
    while cursor.valid() && cursor.key_buf.as_slice() < target {
      cursor.advance();
    }
    cursor
  }
}

/// Bidirectional cursor over a [`BlockRef`].
#[derive(Clone)]
pub struct Cursor<'a> {
  block: BlockRef<'a>,
  entry_idx: usize,
  offset: usize,
  next_offset: usize,
  key_buf: Vec<u8>,
  val: &'a [u8],
}

impl fmt::Debug for Cursor<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Cursor")
      .field("valid", &self.valid())
      .field("entry_idx", &self.entry_idx)
      .finish()
  }
}

impl<'a> Cursor<'a> {
  #[inline]
  fn new_invalid(block: BlockRef<'a>) -> Self {
    Self {
      block,
      entry_idx: block.entry_n as usize,
      offset: 0,
      next_offset: 0,
      key_buf: Vec::new(),
      val: &[],
    }
  }

  #[inline]
  fn invalidate(&mut self) {
    self.entry_idx = self.block.entry_n as usize;
    self.offset = 0;
    self.next_offset = 0;
    self.key_buf.clear();
    self.val = &[];
  }

  #[inline]
  fn set_from_restart(&mut self, restart_idx: usize, off: usize, entry: Entry<'a>) {
    self.entry_idx = restart_idx * (self.block.restart_interval as usize);
    self.offset = off;
    self.next_offset = entry.next_offset;
    self.key_buf.clear();
    self.key_buf.extend_from_slice(entry.suffix);
    self.val = entry.val;
  }

  fn load_restart(&mut self, restart_idx: usize) -> bool {
    let Some(off) = self.block.restarts.get(restart_idx) else {
      self.invalidate();
      return false;
    };
    let Ok(entry) = decode_entry(self.block.data, off) else {
      self.invalidate();
      return false;
    };
    if entry.shared_len != 0 {
      self.invalidate();
      return false;
    }
    self.set_from_restart(restart_idx, off, entry);
    true
  }

  /// Returns `true` if the cursor currently points at a valid entry.
  #[inline]
  pub fn valid(&self) -> bool {
    self.entry_idx < self.block.entry_n as usize
  }

  /// Returns the current key slice, or `None` when invalid.
  #[inline]
  pub fn key(&self) -> Option<&[u8]> {
    self.valid().then_some(self.key_buf.as_slice())
  }

  /// Returns the current borrowed value slice, or `None` when invalid.
  #[inline]
  pub fn val(&self) -> Option<&'a [u8]> {
    self.valid().then_some(self.val)
  }

  /// Moves the cursor to the first entry in the block.
  pub fn seek_to_first(&mut self) {
    if self.block.entry_n == 0 {
      self.invalidate();
      return;
    }
    self.load_restart(0);
  }

  /// Moves the cursor to the last entry in the block.
  pub fn seek_to_last(&mut self) {
    if self.block.entry_n == 0 {
      self.invalidate();
      return;
    }
    let last_idx = self.block.entry_n as usize - 1;
    let restart_idx = last_idx / (self.block.restart_interval as usize);
    if !self.load_restart(restart_idx) {
      return;
    }
    while self.valid() && self.entry_idx < last_idx {
      if !self.advance() {
        break;
      }
    }
  }

  /// Advances to the next entry, returning `true` if the cursor remains valid.
  pub fn advance(&mut self) -> bool {
    if !self.valid() {
      return false;
    }
    let next_idx = self.entry_idx + 1;
    if next_idx >= self.block.entry_n as usize {
      self.invalidate();
      return false;
    }
    let interval = self.block.restart_interval as usize;
    let cur_off = self.next_offset;
    let is_restart = next_idx.is_multiple_of(interval);
    if is_restart {
      let restart_idx = next_idx / interval;
      if self.block.restarts.get(restart_idx) != Some(cur_off) {
        self.invalidate();
        return false;
      }
    }
    let Ok(entry) = decode_entry(self.block.data, cur_off) else {
      self.invalidate();
      return false;
    };
    if is_restart {
      let Some(group_end) = self.block.group_end(next_idx / interval) else {
        self.invalidate();
        return false;
      };
      if entry.shared_len != 0 || entry.next_offset > group_end {
        self.invalidate();
        return false;
      }
    } else {
      let Some(group_end) = self.block.group_end(self.entry_idx / interval) else {
        self.invalidate();
        return false;
      };
      if entry.next_offset > group_end || entry.shared_len > self.key_buf.len() {
        self.invalidate();
        return false;
      }
    }
    self.key_buf.truncate(entry.shared_len);
    self.key_buf.extend_from_slice(entry.suffix);
    self.entry_idx = next_idx;
    self.offset = cur_off;
    self.next_offset = entry.next_offset;
    self.val = entry.val;
    true
  }

  /// Moves to the previous entry, returning `true` if the cursor remains valid.
  pub fn prev(&mut self) -> bool {
    if !self.valid() || self.entry_idx == 0 {
      self.invalidate();
      return false;
    }
    let target_idx = self.entry_idx - 1;
    let stop_off = self.offset;
    let interval = self.block.restart_interval as usize;
    let restart_idx = target_idx / interval;
    if !self.load_restart(restart_idx) {
      return false;
    }
    while self.valid() && self.entry_idx < target_idx {
      if self.next_offset >= stop_off {
        self.invalidate();
        return false;
      }
      if !self.advance() {
        return false;
      }
    }
    if self.next_offset != stop_off {
      self.invalidate();
      return false;
    }
    true
  }
}
