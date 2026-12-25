//! Indexed binary JSONB encoding from a parsed `sonic_rs::Value`.

use sonic_rs::{JsonContainerTrait, JsonType, JsonValueTrait, Value};

use crate::{
  JsonbError, KIND_SCALAR, KIND_SHIFT, MAX_JSON_DEPTH, TAG_CONTAINER, TAG_FALSE, TAG_INT64,
  TAG_NULL, TAG_NUMBER, TAG_STRING, TAG_TRUE,
  build::{pack_jentry, sort_dedup_pairs, write_array_block, write_sorted_object_block},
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
    let mut iter = arr.into_iter();
    return write_array_block(count, out, depth, |_, buf, child_depth| {
      let item = iter
        .next()
        .ok_or(JsonbError::InvalidText("jsonb array element missing"))?;
      write_any_payload(item, buf, child_depth)
    });
  }
  let Some(obj) = value.as_object() else {
    return Err(JsonbError::InvalidText("expected jsonb container"));
  };
  let mut pair_li: Vec<(&str, &Value)> = obj.iter().collect();
  sort_dedup_pairs(&mut pair_li);
  write_sorted_object_block(pair_li, out, depth, write_any_payload)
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
