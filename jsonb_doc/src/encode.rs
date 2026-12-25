//! Indexed binary JSONB encoding from a parsed `sonic_rs::Value`.

use sonic_rs::{JsonContainerTrait, JsonType, JsonValueTrait, Value};

use crate::{
  JsonbError, KIND_ARRAY, KIND_OBJECT, KIND_SCALAR, KIND_SHIFT, MAX_JSON_DEPTH, TAG_CONTAINER,
  TAG_FALSE, TAG_INT64, TAG_NULL, TAG_NUMBER, TAG_STRING, TAG_TRUE,
  build::{pack_header, pack_jentry, sort_dedup_pairs},
};

pub(crate) fn encode_value(
  value: &Value,
  out: &mut Vec<u8>,
  depth: usize,
) -> Result<(), JsonbError> {
  if depth > MAX_JSON_DEPTH {
    return Err(JsonbError::DepthExceeded);
  }
  match value.get_type() {
    JsonType::Object | JsonType::Array => encode_container(value, out, depth),
    _ => {
      let header = (KIND_SCALAR << KIND_SHIFT) | 1;
      out.extend_from_slice(&header.to_le_bytes());
      let entry_pos = out.len();
      out.extend_from_slice(&0_u32.to_le_bytes());
      let payload_start = out.len();
      let tag = write_scalar_payload(value, out)?;
      let payload_len = out.len() - payload_start;
      let entry = pack_jentry(tag, payload_len)?;
      out[entry_pos..entry_pos + 4].copy_from_slice(&entry.to_le_bytes());
      Ok(())
    }
  }
}

fn encode_container(value: &Value, out: &mut Vec<u8>, depth: usize) -> Result<(), JsonbError> {
  if depth >= MAX_JSON_DEPTH {
    return Err(JsonbError::DepthExceeded);
  }
  if let Some(arr) = value.as_array() {
    let count = arr.len();
    let header = pack_header(KIND_ARRAY, count)?;
    out.extend_from_slice(&header.to_le_bytes());
    let table_start = out.len();
    let table_len = count.checked_mul(4).ok_or(JsonbError::OffsetOverflow)?;
    out.resize(
      table_start
        .checked_add(table_len)
        .ok_or(JsonbError::OffsetOverflow)?,
      0,
    );
    let payload_start = out.len();
    for (idx, item) in arr.into_iter().enumerate() {
      let tag = write_any_payload(item, out, depth + 1)?;
      let cumulative_end = out.len() - payload_start;
      let entry = pack_jentry(tag, cumulative_end)?;
      let pos = table_start + idx * 4;
      out[pos..pos + 4].copy_from_slice(&entry.to_le_bytes());
    }
    return Ok(());
  }
  let Some(obj) = value.as_object() else {
    return Err(JsonbError::InvalidText("expected jsonb container"));
  };
  let mut pair_li: Vec<(&str, &Value)> = obj.iter().collect();
  sort_dedup_pairs(&mut pair_li);
  let count = pair_li.len();
  let header = pack_header(KIND_OBJECT, count)?;
  out.extend_from_slice(&header.to_le_bytes());
  let table_start = out.len();
  let jentry_cnt = count.checked_mul(2).ok_or(JsonbError::CountOverflow)?;
  let table_len = jentry_cnt
    .checked_mul(4)
    .ok_or(JsonbError::OffsetOverflow)?;
  out.resize(
    table_start
      .checked_add(table_len)
      .ok_or(JsonbError::OffsetOverflow)?,
    0,
  );
  let payload_start = out.len();

  for (idx, (key, _)) in pair_li.iter().enumerate() {
    out.extend_from_slice(key.as_bytes());
    let cumulative_end = out.len() - payload_start;
    let entry = pack_jentry(TAG_STRING, cumulative_end)?;
    let pos = table_start + idx * 4;
    out[pos..pos + 4].copy_from_slice(&entry.to_le_bytes());
  }
  for (idx, (_, val)) in pair_li.iter().enumerate() {
    let tag = write_any_payload(val, out, depth + 1)?;
    let cumulative_end = out.len() - payload_start;
    let entry = pack_jentry(tag, cumulative_end)?;
    let pos = table_start + (count + idx) * 4;
    out[pos..pos + 4].copy_from_slice(&entry.to_le_bytes());
  }
  Ok(())
}

fn write_any_payload(value: &Value, out: &mut Vec<u8>, depth: usize) -> Result<u32, JsonbError> {
  if depth > MAX_JSON_DEPTH {
    return Err(JsonbError::DepthExceeded);
  }
  match value.get_type() {
    JsonType::Object | JsonType::Array => {
      encode_container(value, out, depth)?;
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
