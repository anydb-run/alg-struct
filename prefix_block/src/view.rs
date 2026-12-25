//! Zero-copy borrowed block view and owned immutable block wrapper.

use alloc::boxed::Box;
use core::{cmp::Ordering, fmt};

use eliasfano::{EliasFano, EliasFanoRef};

use crate::{
  FLAG_U16_RESTARTS, FOOTER_LEN, MAGIC, VERSION, cursor::Cursor, error::Error,
  simd::common_prefix_len, varint::decode_u32,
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

#[inline]
fn cmp_key_with_lcp(entry_slice: &[u8], key_slice: &[u8]) -> (Ordering, usize) {
  let lcp = common_prefix_len(entry_slice, key_slice);
  let ord = if lcp == entry_slice.len() && lcp == key_slice.len() {
    Ordering::Equal
  } else if lcp == entry_slice.len() {
    Ordering::Less
  } else if lcp == key_slice.len() {
    Ordering::Greater
  } else {
    entry_slice[lcp].cmp(&key_slice[lcp])
  };
  (ord, lcp)
}

#[derive(Clone, Copy)]
pub(crate) enum RestartTable<'a> {
  U16(&'a [u8]),
  Ef(EliasFanoRef<'a>),
}

impl<'a> RestartTable<'a> {
  #[inline]
  pub(crate) fn len(self) -> usize {
    match self {
      Self::U16(bytes) => bytes.len() / 2,
      Self::Ef(ef) => ef.len(),
    }
  }

  #[inline]
  pub(crate) fn get(self, idx: usize) -> Option<usize> {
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

#[derive(Clone, Copy)]
pub(crate) struct RestartCandidate {
  pub(crate) restart_idx: usize,
  next_offset: usize,
  key_len: usize,
  lcp: usize,
}

pub(crate) enum RestartSearch<'a> {
  Exact {
    restart_idx: usize,
    off: usize,
    entry: Entry<'a>,
  },
  Below(Option<RestartCandidate>),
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
  pub(crate) restarts: RestartTable<'a>,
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
  pub(crate) fn group_end(&self, restart_idx: usize) -> Option<usize> {
    if restart_idx + 1 < self.restarts.len() {
      self.restarts.get(restart_idx + 1)
    } else {
      Some(self.data.len())
    }
  }

  #[inline]
  fn decode_restart_val(&self, restart_idx: usize) -> Option<&'a [u8]> {
    let off = self.restarts.get(restart_idx)?;
    decode_entry(self.data, off).ok().map(|entry| entry.val)
  }

  pub(crate) fn search_restart(&self, key: &[u8]) -> Option<RestartSearch<'a>> {
    if self.entry_n == 0 {
      return None;
    }

    let mut lo = 0usize;
    let mut hi = self.restarts.len();
    let mut best_restart: Option<RestartCandidate> = None;

    while lo < hi {
      let mid = lo + (hi - lo) / 2;
      let off = self.restarts.get(mid)?;
      let entry = decode_entry(self.data, off).ok()?;
      if entry.shared_len != 0 {
        return None;
      }
      let (ord, lcp) = cmp_key_with_lcp(entry.suffix, key);
      match ord {
        Ordering::Equal => {
          return Some(RestartSearch::Exact {
            restart_idx: mid,
            off,
            entry,
          });
        }
        Ordering::Less => {
          best_restart = Some(RestartCandidate {
            restart_idx: mid,
            next_offset: entry.next_offset,
            key_len: entry.suffix.len(),
            lcp,
          });
          lo = mid + 1;
        }
        Ordering::Greater => hi = mid,
      }
    }

    Some(RestartSearch::Below(best_restart))
  }

  fn scan_group_for_key(
    &self,
    cand: RestartCandidate,
    key: &[u8],
    lower_bound: bool,
  ) -> Option<&'a [u8]> {
    let group_idx = cand.restart_idx;
    let mut pos = cand.next_offset;
    let mut prev_len = cand.key_len;
    let mut lcp = cand.lcp;
    let group_end = self.group_end(group_idx)?;
    let interval = self.restart_interval as usize;
    let max_step = interval.saturating_sub(1);
    let group_rem = (self.entry_n as usize).saturating_sub(group_idx * interval + 1);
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
        Ordering::Greater => {
          // Entry matches `prev_key` at diverging byte `lcp`, so it stays `< key`.
        }
        Ordering::Equal => {
          let (ord, delta) = cmp_key_with_lcp(entry.suffix, &key[lcp..]);
          let new_lcp = lcp + delta;
          match ord {
            Ordering::Equal => return Some(entry.val),
            Ordering::Less => lcp = new_lcp,
            Ordering::Greater => return lower_bound.then_some(entry.val),
          }
        }
        Ordering::Less => {
          // In a strictly sorted block, diverging before `lcp` implies `entry > key`.
          return lower_bound.then_some(entry.val);
        }
      }
    }

    if lower_bound && group_idx + 1 < self.restarts.len() {
      return self.decode_restart_val(group_idx + 1);
    }
    None
  }

  /// Looks up `key` without heap allocation, returning a borrowed value slice on exact match.
  pub fn get(&self, key: &[u8]) -> Option<&'a [u8]> {
    match self.search_restart(key)? {
      RestartSearch::Exact { entry, .. } => Some(entry.val),
      RestartSearch::Below(Some(cand)) => self.scan_group_for_key(cand, key, false),
      RestartSearch::Below(None) => None,
    }
  }

  /// Returns the value slice of the first entry whose key is `>= key` without heap allocation.
  pub fn lower_bound(&self, key: &[u8]) -> Option<&'a [u8]> {
    match self.search_restart(key)? {
      RestartSearch::Exact { entry, .. } => Some(entry.val),
      RestartSearch::Below(Some(cand)) => self.scan_group_for_key(cand, key, true),
      RestartSearch::Below(None) => self.decode_restart_val(0),
    }
  }
}
