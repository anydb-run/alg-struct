//! Canonical JSON text rendering and canonical equality key serialization.

use core::str::from_utf8;

use hipstr::LocalHipByt;
use itoa::Buffer;

use crate::{
  JSONB_BIN_MAGIC, JsonbDoc, JsonbError, KIND_ARRAY, KIND_OBJECT, KIND_SCALAR, KIND_SHIFT,
  MAX_JSON_DEPTH, OFF_MASK, TAG_CONTAINER, TAG_FALSE, TAG_INT64, TAG_NULL, TAG_NUMBER, TAG_SHIFT,
  TAG_STRING, TAG_TRUE,
  escape::{JsonSink, write_escaped_json_sink},
  num_cmp::write_canonical_decimal_text,
  reader::{JsonbContainer, JsonbRef, JsonbValRef},
};

/// Validates untrusted binary JSONB bytes and renders canonical JSON text.
///
/// Enforces magic byte, structural integrity, UTF-8 validity, and
/// [`MAX_JSON_DEPTH`] without truncating or swallowing errors.
pub fn render_raw_to_string(raw: &[u8]) -> Result<String, JsonbError> {
  let view = JsonbRef::try_from_bytes(raw)?;
  view.try_to_json_string()
}

impl JsonbRef<'_> {
  /// Formats the document as canonical UTF-8 JSON text into a byte buffer.
  #[inline]
  pub fn write_json(&self, out: &mut Vec<u8>) {
    self.container().write_json(out);
  }

  /// Formats the document as canonical UTF-8 JSON text into a `String`.
  #[inline]
  pub fn write_json_string(&self, out: &mut String) {
    self.container().write_json_string(out);
  }

  /// Formats the document into a byte buffer while enforcing [`MAX_JSON_DEPTH`]
  /// and container integrity.
  #[inline]
  pub fn try_write_json(&self, out: &mut Vec<u8>) -> Result<(), JsonbError> {
    self.container().try_write_json(out)
  }

  /// Formats the document into a `String` while enforcing [`MAX_JSON_DEPTH`]
  /// and container integrity.
  #[inline]
  pub fn try_write_json_string(&self, out: &mut String) -> Result<(), JsonbError> {
    self.container().try_write_json_string(out)
  }

  /// Formats the document into a new canonical JSON `String`, propagating errors.
  pub fn try_to_json_string(&self) -> Result<String, JsonbError> {
    let mut out = String::with_capacity(self.as_bytes().len());
    self.try_write_json_string(&mut out)?;
    Ok(out)
  }

  /// Writes the canonical equality key form of this document.
  ///
  /// Byte equality of this form matches [`Ord`] on JSONB values: every number
  /// is normalized to canonical decimal text (so `1` and `1.0` share one key)
  /// and object keys are already stored in canonical order. The form is not
  /// order-preserving and must never back range or sort pushdown.
  #[inline]
  pub fn write_canonical_key(&self, out: &mut Vec<u8>) {
    self.container().write_canonical_json(out, 0);
  }
}

impl JsonbContainer<'_> {
  /// Formats the container as canonical UTF-8 JSON text into a byte buffer.
  #[inline]
  pub fn write_json(&self, out: &mut Vec<u8>) {
    let _ = self.try_write_json_sink(out, 0);
  }

  /// Formats the container as canonical UTF-8 JSON text into a `String`.
  #[inline]
  pub fn write_json_string(&self, out: &mut String) {
    let _ = self.try_write_json_sink(out, 0);
  }

  /// Formats the container into a byte buffer while enforcing [`MAX_JSON_DEPTH`].
  #[inline]
  pub fn try_write_json(&self, out: &mut Vec<u8>) -> Result<(), JsonbError> {
    self.try_write_json_sink(out, 0)
  }

  /// Formats the container into a `String` while enforcing [`MAX_JSON_DEPTH`].
  #[inline]
  pub fn try_write_json_string(&self, out: &mut String) -> Result<(), JsonbError> {
    self.try_write_json_sink(out, 0)
  }

  pub(crate) fn try_write_json_sink(
    &self,
    out: &mut impl JsonSink,
    depth: usize,
  ) -> Result<(), JsonbError> {
    if depth >= MAX_JSON_DEPTH {
      return Err(JsonbError::DepthExceeded);
    }
    let (kind_tag, count) = self.header();
    match kind_tag {
      KIND_SCALAR => {
        let val = self
          .scalar_val()
          .ok_or(JsonbError::InvalidBinary("missing scalar entry"))?;
        val.try_write_json_sink(out, depth)
      }
      KIND_ARRAY => {
        out.push_ascii(b'[');
        for idx in 0..count {
          if idx != 0 {
            out.push_ascii(b',');
          }
          let item = self
            .entry(idx)
            .ok_or(JsonbError::InvalidBinary("truncated array entry"))?;
          item.try_write_json_sink(out, depth + 1)?;
        }
        out.push_ascii(b']');
        Ok(())
      }
      KIND_OBJECT => {
        out.push_ascii(b'{');
        for idx in 0..count {
          if idx != 0 {
            out.push_ascii(b',');
          }
          let (key, val) = self.object_pair(idx).ok_or(JsonbError::InvalidBinary(
            "truncated or invalid object pair",
          ))?;
          write_escaped_json_sink(key, out);
          out.push_ascii(b':');
          val.try_write_json_sink(out, depth + 1)?;
        }
        out.push_ascii(b'}');
        Ok(())
      }
      _ => Err(JsonbError::InvalidBinary("unknown container kind")),
    }
  }

  /// Writes a canonical byte form whose equality matches [`Ord`].
  pub(crate) fn write_canonical_json(&self, out: &mut Vec<u8>, depth: usize) {
    if depth >= MAX_JSON_DEPTH {
      return;
    }
    let (kind_tag, count) = self.header();
    match kind_tag {
      KIND_SCALAR => {
        if let Some(val) = self.scalar_val() {
          val.write_canonical_json(out, depth);
        }
      }
      KIND_ARRAY => {
        out.push(b'[');
        for idx in 0..count {
          if idx != 0 {
            out.push(b',');
          }
          if let Some(item) = self.entry(idx) {
            item.write_canonical_json(out, depth + 1);
          }
        }
        out.push(b']');
      }
      KIND_OBJECT => {
        out.push(b'{');
        for idx in 0..count {
          if idx != 0 {
            out.push(b',');
          }
          if let Some((key, val)) = self.object_pair(idx) {
            write_escaped_json_sink(key, out);
            out.push(b':');
            val.write_canonical_json(out, depth + 1);
          }
        }
        out.push(b'}');
      }
      _ => {}
    }
  }
}

impl JsonbValRef<'_> {
  /// Appends `->>` / `#>>` text form to `out`.
  ///
  /// Returns `false` when the value is JSON `null`.
  pub fn write_text(&self, out: &mut Vec<u8>) -> bool {
    match self.tag {
      TAG_NULL => return false,
      TAG_STRING => out.extend_from_slice(self.data),
      _ => self.write_json(out),
    }
    true
  }

  /// Builds a standalone owned document for `->` / `#>`.
  ///
  /// The bytes are produced by the validated reader, so they need no second
  /// structural validation.
  pub fn to_doc(&self) -> JsonbDoc {
    let mut out = Vec::with_capacity(self.data.len().saturating_add(9));
    self.write_root_bin(&mut out);
    JsonbDoc::from_validated(LocalHipByt::from(out))
  }

  /// Writes a standalone root binary document into `out` and borrows it back.
  ///
  /// This is the controlled constructor for a [`JsonbRef`] over caller-owned
  /// storage: the bytes come from this already validated value, so the view
  /// needs no second structural validation.
  pub fn write_root_bin_ref<'a>(&self, out: &'a mut Vec<u8>) -> JsonbRef<'a> {
    self.write_root_bin(out);
    JsonbRef::from_doc_validated(out.as_slice())
  }

  /// Writes a standalone root binary `[JSONB_BIN_MAGIC, ...]` document for `->` / `#>`.
  pub fn write_root_bin(&self, out: &mut Vec<u8>) {
    out.push(JSONB_BIN_MAGIC);
    if self.tag == TAG_CONTAINER {
      out.extend_from_slice(self.data);
      return;
    }
    let header = (KIND_SCALAR << KIND_SHIFT) | 1;
    let payload_len = u32::try_from(self.data.len()).unwrap_or(OFF_MASK) & OFF_MASK;
    let entry = (self.tag << TAG_SHIFT) | payload_len;
    out.extend_from_slice(&header.to_le_bytes());
    out.extend_from_slice(&entry.to_le_bytes());
    out.extend_from_slice(self.data);
  }

  /// Formats this value as canonical JSON UTF-8 text into a byte buffer.
  #[inline]
  pub fn write_json(&self, out: &mut Vec<u8>) {
    let _ = self.try_write_json_sink(out, 0);
  }

  /// Formats this value as canonical JSON UTF-8 text into a `String`.
  #[inline]
  pub fn write_json_string(&self, out: &mut String) {
    let _ = self.try_write_json_sink(out, 0);
  }

  /// Formats this value into a byte buffer while enforcing [`MAX_JSON_DEPTH`].
  #[inline]
  pub fn try_write_json(&self, out: &mut Vec<u8>) -> Result<(), JsonbError> {
    self.try_write_json_sink(out, 0)
  }

  /// Formats this value into a `String` while enforcing [`MAX_JSON_DEPTH`].
  #[inline]
  pub fn try_write_json_string(&self, out: &mut String) -> Result<(), JsonbError> {
    self.try_write_json_sink(out, 0)
  }

  pub(crate) fn try_write_json_sink(
    &self,
    out: &mut impl JsonSink,
    depth: usize,
  ) -> Result<(), JsonbError> {
    if depth > MAX_JSON_DEPTH {
      return Err(JsonbError::DepthExceeded);
    }
    match self.tag {
      TAG_NULL => out.push_str_slice("null"),
      TAG_FALSE => out.push_str_slice("false"),
      TAG_TRUE => out.push_str_slice("true"),
      TAG_INT64 => {
        let val = self
          .as_i64()
          .ok_or(JsonbError::InvalidBinary("int64 entry must be 8 bytes"))?;
        out.push_str_slice(Buffer::new().format(val));
      }
      TAG_NUMBER => out.push_ascii_bytes(self.data),
      TAG_STRING => {
        let text = from_utf8(self.data)
          .map_err(|_| JsonbError::InvalidBinary("invalid utf-8 in string entry"))?;
        write_escaped_json_sink(text, out);
      }
      TAG_CONTAINER => JsonbContainer::from_validated(self.data).try_write_json_sink(out, depth)?,
      _ => return Err(JsonbError::InvalidBinary("unknown jentry tag")),
    }
    Ok(())
  }

  /// Writes the canonical equality key form of this value.
  pub(crate) fn write_canonical_json(&self, out: &mut Vec<u8>, depth: usize) {
    if depth > MAX_JSON_DEPTH {
      return;
    }
    match self.tag {
      TAG_NULL => out.extend_from_slice(b"null"),
      TAG_FALSE => out.extend_from_slice(b"false"),
      TAG_TRUE => out.extend_from_slice(b"true"),
      TAG_INT64 => {
        if let Some(val) = self.as_i64() {
          write_canonical_decimal_text(Buffer::new().format(val).as_bytes(), out);
        }
      }
      TAG_NUMBER => write_canonical_decimal_text(self.data, out),
      TAG_STRING => {
        if let Ok(text) = from_utf8(self.data) {
          write_escaped_json_sink(text, out);
        }
      }
      TAG_CONTAINER => {
        JsonbContainer::from_validated(self.data).write_canonical_json(out, depth);
      }
      _ => {}
    }
  }
}
