//! Indexed binary JSONB encoding from `sonic_rs::Value` or raw JSON text.

use core::str::from_utf8;

use sonic_rs::{JsonContainerTrait, JsonType, JsonValueTrait, Value};

use crate::{
  JsonbError, KIND_SCALAR, KIND_SHIFT, TAG_CONTAINER, TAG_FALSE, TAG_INT64, TAG_NULL, TAG_NUMBER,
  TAG_STRING, TAG_TRUE,
  build::{
    pack_jentry, sort_dedup_pairs, write_array_block_with_depth,
    write_sorted_object_block_with_depth,
  },
  validate::is_json_number,
};

pub(crate) fn encode_value_with_depth(
  value: &Value,
  out: &mut Vec<u8>,
  depth: usize,
  max_depth: usize,
) -> Result<(), JsonbError> {
  if depth > max_depth {
    return Err(JsonbError::DepthExceeded);
  }
  match value.get_type() {
    JsonType::Object | JsonType::Array => encode_container(value, out, depth, max_depth),
    _ => write_root_scalar(out, |buf| write_scalar_payload(value, buf)),
  }
}

fn write_root_scalar(
  out: &mut Vec<u8>,
  write_payload: impl FnOnce(&mut Vec<u8>) -> Result<u32, JsonbError>,
) -> Result<(), JsonbError> {
  let header = (KIND_SCALAR << KIND_SHIFT) | 1;
  out.extend_from_slice(&header.to_le_bytes());
  let entry_pos = out.len();
  out.extend_from_slice(&0_u32.to_le_bytes());
  let payload_start = out.len();
  let tag = write_payload(out)?;
  let payload_len = out.len() - payload_start;
  let entry = pack_jentry(tag, payload_len)?;
  out[entry_pos..entry_pos + 4].copy_from_slice(&entry.to_le_bytes());
  Ok(())
}

fn encode_container(
  value: &Value,
  out: &mut Vec<u8>,
  depth: usize,
  max_depth: usize,
) -> Result<(), JsonbError> {
  if depth >= max_depth {
    return Err(JsonbError::DepthExceeded);
  }
  if let Some(arr) = value.as_array() {
    let count = arr.len();
    let mut iter = arr.into_iter();
    return write_array_block_with_depth(count, out, depth, max_depth, |_, buf, child_depth| {
      let item = iter
        .next()
        .ok_or(JsonbError::InvalidText("jsonb array element missing"))?;
      write_any_payload(item, buf, child_depth, max_depth)
    });
  }
  let Some(obj) = value.as_object() else {
    return Err(JsonbError::InvalidText("expected jsonb container"));
  };
  let mut pair_li: Vec<(&str, &Value)> = obj.iter().collect();
  sort_dedup_pairs(&mut pair_li);
  write_sorted_object_block_with_depth(pair_li, out, depth, max_depth, |val, buf, child_depth| {
    write_any_payload(val, buf, child_depth, max_depth)
  })
}

fn write_any_payload(
  value: &Value,
  out: &mut Vec<u8>,
  depth: usize,
  max_depth: usize,
) -> Result<u32, JsonbError> {
  if depth > max_depth {
    return Err(JsonbError::DepthExceeded);
  }
  match value.get_type() {
    JsonType::Object | JsonType::Array => {
      encode_container(value, out, depth, max_depth)?;
      Ok(TAG_CONTAINER)
    }
    _ => write_scalar_payload(value, out),
  }
}

fn write_scalar_payload(value: &Value, out: &mut Vec<u8>) -> Result<u32, JsonbError> {
  match value.get_type() {
    JsonType::Null => Ok(TAG_NULL),
    JsonType::Boolean => {
      if value.as_bool() == Some(true) {
        Ok(TAG_TRUE)
      } else {
        Ok(TAG_FALSE)
      }
    }
    JsonType::Number => {
      if let Some(int_val) = value.as_i64() {
        out.extend_from_slice(&int_val.to_le_bytes());
        Ok(TAG_INT64)
      } else {
        let rendered = sonic_rs::to_string(value)
          .map_err(|_| JsonbError::InvalidText("jsonb number encode failed"))?;
        out.extend_from_slice(rendered.as_bytes());
        Ok(TAG_NUMBER)
      }
    }
    JsonType::String => {
      let text = value
        .as_str()
        .ok_or(JsonbError::InvalidText("jsonb string missing"))?;
      out.extend_from_slice(text.as_bytes());
      Ok(TAG_STRING)
    }
    _ => Err(JsonbError::InvalidText("expected jsonb scalar")),
  }
}

enum ParsedJson<'a> {
  Null,
  Bool(bool),
  Int64(i64),
  Number(&'a [u8]),
  String(String),
  Array(Vec<ParsedJson<'a>>),
  Object(Vec<(String, ParsedJson<'a>)>),
}

/// Parses and encodes UTF-8 JSON text directly when nesting exceeds `sonic_rs`'s
/// built-in recursion ceiling (`254`).
pub(crate) fn encode_json_bytes_direct(
  raw: &[u8],
  out: &mut Vec<u8>,
  max_depth: usize,
) -> Result<(), JsonbError> {
  let mut pos = 0_usize;
  let parsed = parse_json_val(raw, &mut pos, 0, max_depth)?;
  skip_ws(raw, &mut pos);
  if pos != raw.len() {
    return Err(JsonbError::InvalidText("invalid jsonb text document"));
  }
  encode_parsed(&parsed, out, 0, max_depth)
}

fn encode_parsed(
  val: &ParsedJson<'_>,
  out: &mut Vec<u8>,
  depth: usize,
  max_depth: usize,
) -> Result<(), JsonbError> {
  if depth > max_depth {
    return Err(JsonbError::DepthExceeded);
  }
  match val {
    ParsedJson::Array(_) | ParsedJson::Object(_) => {
      encode_parsed_container(val, out, depth, max_depth)
    }
    _ => write_root_scalar(out, |buf| write_parsed_scalar(val, buf)),
  }
}

fn encode_parsed_container(
  val: &ParsedJson<'_>,
  out: &mut Vec<u8>,
  depth: usize,
  max_depth: usize,
) -> Result<(), JsonbError> {
  if depth >= max_depth {
    return Err(JsonbError::DepthExceeded);
  }
  match val {
    ParsedJson::Array(items) => write_array_block_with_depth(
      items.len(),
      out,
      depth,
      max_depth,
      |idx, buf, child_depth| {
        let item = items
          .get(idx)
          .ok_or(JsonbError::InvalidText("jsonb array element missing"))?;
        write_parsed_any(item, buf, child_depth, max_depth)
      },
    ),
    ParsedJson::Object(pairs) => {
      let mut pair_li: Vec<(&str, &ParsedJson<'_>)> =
        pairs.iter().map(|(k, v)| (k.as_str(), v)).collect();
      sort_dedup_pairs(&mut pair_li);
      write_sorted_object_block_with_depth(
        pair_li,
        out,
        depth,
        max_depth,
        |item, buf, child_depth| write_parsed_any(item, buf, child_depth, max_depth),
      )
    }
    _ => Err(JsonbError::InvalidText("expected jsonb container")),
  }
}

fn write_parsed_any(
  val: &ParsedJson<'_>,
  out: &mut Vec<u8>,
  depth: usize,
  max_depth: usize,
) -> Result<u32, JsonbError> {
  if depth > max_depth {
    return Err(JsonbError::DepthExceeded);
  }
  match val {
    ParsedJson::Array(_) | ParsedJson::Object(_) => {
      encode_parsed_container(val, out, depth, max_depth)?;
      Ok(TAG_CONTAINER)
    }
    _ => write_parsed_scalar(val, out),
  }
}

fn write_parsed_scalar(val: &ParsedJson<'_>, out: &mut Vec<u8>) -> Result<u32, JsonbError> {
  match val {
    ParsedJson::Null => Ok(TAG_NULL),
    ParsedJson::Bool(true) => Ok(TAG_TRUE),
    ParsedJson::Bool(false) => Ok(TAG_FALSE),
    ParsedJson::Int64(num) => {
      out.extend_from_slice(&num.to_le_bytes());
      Ok(TAG_INT64)
    }
    ParsedJson::Number(raw) => {
      out.extend_from_slice(raw);
      Ok(TAG_NUMBER)
    }
    ParsedJson::String(text) => {
      out.extend_from_slice(text.as_bytes());
      Ok(TAG_STRING)
    }
    ParsedJson::Array(_) | ParsedJson::Object(_) => {
      Err(JsonbError::InvalidText("expected jsonb scalar"))
    }
  }
}

fn skip_ws(bytes: &[u8], pos: &mut usize) {
  while bytes.get(*pos).is_some_and(u8::is_ascii_whitespace) {
    *pos += 1;
  }
}

fn parse_json_val<'a>(
  bytes: &'a [u8],
  pos: &mut usize,
  depth: usize,
  max_depth: usize,
) -> Result<ParsedJson<'a>, JsonbError> {
  skip_ws(bytes, pos);
  match bytes.get(*pos) {
    Some(b'n') if bytes[*pos..].starts_with(b"null") => {
      *pos += 4;
      Ok(ParsedJson::Null)
    }
    Some(b't') if bytes[*pos..].starts_with(b"true") => {
      *pos += 4;
      Ok(ParsedJson::Bool(true))
    }
    Some(b'f') if bytes[*pos..].starts_with(b"false") => {
      *pos += 5;
      Ok(ParsedJson::Bool(false))
    }
    Some(b'"') => Ok(ParsedJson::String(parse_json_str(bytes, pos)?)),
    Some(b'[') => parse_json_arr(bytes, pos, depth, max_depth),
    Some(b'{') => parse_json_obj(bytes, pos, depth, max_depth),
    Some(b'-' | b'0'..=b'9') => parse_json_num(bytes, pos),
    _ => Err(JsonbError::InvalidText("invalid jsonb text document")),
  }
}

fn parse_hex4(bytes: &[u8], pos: &mut usize) -> Result<u16, JsonbError> {
  let end = pos
    .checked_add(4)
    .ok_or(JsonbError::InvalidText("invalid jsonb unicode escape"))?;
  let slice = bytes
    .get(*pos..end)
    .ok_or(JsonbError::InvalidText("invalid jsonb unicode escape"))?;
  let text = from_utf8(slice).map_err(|_| JsonbError::InvalidText("invalid jsonb text"))?;
  let code = u16::from_str_radix(text, 16)
    .map_err(|_| JsonbError::InvalidText("invalid jsonb unicode escape"))?;
  *pos = end;
  Ok(code)
}

fn parse_json_str(bytes: &[u8], pos: &mut usize) -> Result<String, JsonbError> {
  *pos += 1;
  let mut out = String::new();
  while *pos < bytes.len() {
    let byte = bytes[*pos];
    if byte < 0x20 {
      return Err(JsonbError::InvalidText("unescaped control character"));
    }
    *pos += 1;
    if byte == b'"' {
      return Ok(out);
    }
    if byte == b'\\' {
      let esc = *bytes
        .get(*pos)
        .ok_or(JsonbError::InvalidText("unterminated jsonb escape"))?;
      *pos += 1;
      match esc {
        b'"' => out.push('"'),
        b'\\' => out.push('\\'),
        b'/' => out.push('/'),
        b'b' => out.push('\x08'),
        b'f' => out.push('\x0c'),
        b'n' => out.push('\n'),
        b'r' => out.push('\r'),
        b't' => out.push('\t'),
        b'u' => {
          let first = parse_hex4(bytes, pos)?;
          if (0xD800..=0xDBFF).contains(&first) {
            let Some(prefix_end) = pos.checked_add(2) else {
              return Err(JsonbError::InvalidText("unpaired jsonb utf-16 surrogate"));
            };
            if bytes.get(*pos..prefix_end) != Some(b"\\u") {
              return Err(JsonbError::InvalidText("unpaired jsonb utf-16 surrogate"));
            }
            *pos = prefix_end;
            let second = parse_hex4(bytes, pos)?;
            if !(0xDC00..=0xDFFF).contains(&second) {
              return Err(JsonbError::InvalidText("invalid jsonb utf-16 surrogate"));
            }
            let cp = 0x10000 + ((u32::from(first) - 0xD800) << 10) + (u32::from(second) - 0xDC00);
            let ch = char::from_u32(cp)
              .ok_or(JsonbError::InvalidText("invalid jsonb unicode codepoint"))?;
            out.push(ch);
          } else {
            let ch = char::from_u32(u32::from(first))
              .ok_or(JsonbError::InvalidText("unpaired jsonb utf-16 surrogate"))?;
            out.push(ch);
          }
        }
        _ => return Err(JsonbError::InvalidText("invalid jsonb escape")),
      }
    } else {
      let start = *pos - 1;
      while *pos < bytes.len() && bytes[*pos] != b'"' && bytes[*pos] != b'\\' && bytes[*pos] >= 0x20
      {
        *pos += 1;
      }
      let chunk = from_utf8(&bytes[start..*pos])
        .map_err(|_| JsonbError::InvalidText("invalid utf-8 in jsonb string"))?;
      out.push_str(chunk);
    }
  }
  Err(JsonbError::InvalidText("unterminated jsonb string"))
}

fn parse_json_num<'a>(bytes: &'a [u8], pos: &mut usize) -> Result<ParsedJson<'a>, JsonbError> {
  let start = *pos;
  while bytes
    .get(*pos)
    .is_some_and(|&b| matches!(b, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-'))
  {
    *pos += 1;
  }
  let raw = &bytes[start..*pos];
  if !is_json_number(raw) {
    return Err(JsonbError::InvalidText("invalid jsonb number"));
  }
  let text = from_utf8(raw).map_err(|_| JsonbError::InvalidText("invalid jsonb number"))?;
  if !text.contains(['.', 'e', 'E'])
    && let Ok(num) = text.parse::<i64>()
  {
    return Ok(ParsedJson::Int64(num));
  }
  Ok(ParsedJson::Number(raw))
}

fn parse_json_arr<'a>(
  bytes: &'a [u8],
  pos: &mut usize,
  depth: usize,
  max_depth: usize,
) -> Result<ParsedJson<'a>, JsonbError> {
  if depth >= max_depth {
    return Err(JsonbError::DepthExceeded);
  }
  *pos += 1;
  let mut items = Vec::new();
  skip_ws(bytes, pos);
  if bytes.get(*pos) == Some(&b']') {
    *pos += 1;
    return Ok(ParsedJson::Array(items));
  }
  loop {
    items.push(parse_json_val(bytes, pos, depth + 1, max_depth)?);
    skip_ws(bytes, pos);
    match bytes.get(*pos) {
      Some(b',') => *pos += 1,
      Some(b']') => {
        *pos += 1;
        return Ok(ParsedJson::Array(items));
      }
      _ => return Err(JsonbError::InvalidText("invalid jsonb array")),
    }
  }
}

fn parse_json_obj<'a>(
  bytes: &'a [u8],
  pos: &mut usize,
  depth: usize,
  max_depth: usize,
) -> Result<ParsedJson<'a>, JsonbError> {
  if depth >= max_depth {
    return Err(JsonbError::DepthExceeded);
  }
  *pos += 1;
  let mut pairs = Vec::new();
  skip_ws(bytes, pos);
  if bytes.get(*pos) == Some(&b'}') {
    *pos += 1;
    return Ok(ParsedJson::Object(pairs));
  }
  loop {
    skip_ws(bytes, pos);
    if bytes.get(*pos) != Some(&b'"') {
      return Err(JsonbError::InvalidText("expected jsonb object key"));
    }
    let key = parse_json_str(bytes, pos)?;
    skip_ws(bytes, pos);
    if bytes.get(*pos) != Some(&b':') {
      return Err(JsonbError::InvalidText("expected ':' in jsonb object"));
    }
    *pos += 1;
    let val = parse_json_val(bytes, pos, depth + 1, max_depth)?;
    pairs.push((key, val));
    skip_ws(bytes, pos);
    match bytes.get(*pos) {
      Some(b',') => *pos += 1,
      Some(b'}') => {
        *pos += 1;
        return Ok(ParsedJson::Object(pairs));
      }
      _ => return Err(JsonbError::InvalidText("invalid jsonb object")),
    }
  }
}
