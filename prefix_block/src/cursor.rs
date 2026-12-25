//! Bidirectional cursor over a [`BlockRef`].

use alloc::vec::Vec;
use core::fmt;

use crate::view::{BlockRef, Entry, RestartSearch, decode_entry};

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
  pub(crate) fn new_invalid(block: BlockRef<'a>) -> Self {
    Self {
      block,
      entry_idx: block.len(),
      offset: 0,
      next_offset: 0,
      key_buf: Vec::new(),
      val: &[],
    }
  }

  #[inline]
  fn invalidate(&mut self) {
    self.entry_idx = self.block.len();
    self.offset = 0;
    self.next_offset = 0;
    self.key_buf.clear();
    self.val = &[];
  }

  #[inline]
  pub(crate) fn set_from_restart(&mut self, restart_idx: usize, off: usize, entry: Entry<'a>) {
    self.entry_idx = restart_idx * (self.block.restart_interval() as usize);
    self.offset = off;
    self.next_offset = entry.next_offset;
    self.key_buf.clear();
    self.key_buf.extend_from_slice(entry.suffix);
    self.val = entry.val;
  }

  pub(crate) fn load_restart(&mut self, restart_idx: usize) -> bool {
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
    self.entry_idx < self.block.len()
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
    if self.block.is_empty() {
      self.invalidate();
      return;
    }
    self.load_restart(0);
  }

  /// Moves the cursor to the last entry in the block.
  pub fn seek_to_last(&mut self) {
    if self.block.is_empty() {
      self.invalidate();
      return;
    }
    let last_idx = self.block.len() - 1;
    let restart_idx = last_idx / (self.block.restart_interval() as usize);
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
    if next_idx >= self.block.len() {
      self.invalidate();
      return false;
    }
    let interval = self.block.restart_interval() as usize;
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
    let interval = self.block.restart_interval() as usize;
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

impl<'a> BlockRef<'a> {
  /// Returns a cursor positioned at the first entry, or invalid if the block is empty.
  pub fn iter(&self) -> Cursor<'a> {
    let mut cursor = Cursor::new_invalid(*self);
    cursor.seek_to_first();
    cursor
  }

  /// Returns a cursor positioned at the first entry whose key is `>= target`.
  pub fn seek(&self, target: &[u8]) -> Cursor<'a> {
    let mut cursor = Cursor::new_invalid(*self);
    let Some(hit) = self.search_restart(target) else {
      return cursor;
    };
    match hit {
      RestartSearch::Exact {
        restart_idx,
        off,
        entry,
      } => {
        cursor.set_from_restart(restart_idx, off, entry);
        cursor
      }
      RestartSearch::Below(cand) => {
        let start_restart = cand.map_or(0, |c| c.restart_idx);
        if !cursor.load_restart(start_restart) {
          return cursor;
        }
        while cursor.valid() && cursor.key_buf.as_slice() < target {
          cursor.advance();
        }
        cursor
      }
    }
  }
}
