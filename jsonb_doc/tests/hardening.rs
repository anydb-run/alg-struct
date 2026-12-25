use jsonb_doc::{
  JSONB_BIN_MAGIC, JsonbDoc, JsonbError, JsonbKind, JsonbRef, JsonbTag, MAX_CONTAINER_COUNT,
  MAX_CONTAINER_PAYLOAD, MAX_JSON_DEPTH, build_array_with, build_object_with, build_scalar_with,
  render_raw_to_string, write_embedded_jsonb,
};

const KIND_SHIFT: u32 = 30;
const TAG_SHIFT: u32 = 29;
const KIND_ARRAY: u32 = 1;
const KIND_OBJECT: u32 = 2;
const KIND_SCALAR: u32 = 3;
const TAG_INT64: u32 = 3;
const TAG_NUMBER: u32 = 4;
const TAG_STRING: u32 = 5;
const TAG_CONTAINER: u32 = 6;

fn build_deep_binary_array(levels: usize) -> Vec<u8> {
  let mut inner = Vec::new();
  inner.extend_from_slice(&(KIND_ARRAY << KIND_SHIFT).to_le_bytes());
  for _ in 1..levels {
    let mut outer = Vec::with_capacity(8 + inner.len());
    outer.extend_from_slice(&((KIND_ARRAY << KIND_SHIFT) | 1).to_le_bytes());
    let len_u32 = u32::try_from(inner.len()).unwrap_or(u32::MAX);
    outer.extend_from_slice(&((TAG_CONTAINER << TAG_SHIFT) | len_u32).to_le_bytes());
    outer.extend_from_slice(&inner);
    inner = outer;
  }
  let mut doc = Vec::with_capacity(1 + inner.len());
  doc.push(JSONB_BIN_MAGIC);
  doc.extend_from_slice(&inner);
  doc
}

fn scalar_container_block(value: i64) -> Vec<u8> {
  let mut block = Vec::with_capacity(16);
  block.extend_from_slice(&((KIND_SCALAR << KIND_SHIFT) | 1).to_le_bytes());
  block.extend_from_slice(&((TAG_INT64 << TAG_SHIFT) | 8).to_le_bytes());
  block.extend_from_slice(&value.to_le_bytes());
  block
}

fn number_scalar_doc(payload: &[u8]) -> Vec<u8> {
  let mut raw = vec![JSONB_BIN_MAGIC];
  raw.extend_from_slice(&((KIND_SCALAR << KIND_SHIFT) | 1).to_le_bytes());
  let len_u32 = u32::try_from(payload.len()).unwrap_or(u32::MAX);
  raw.extend_from_slice(&((TAG_NUMBER << TAG_SHIFT) | len_u32).to_le_bytes());
  raw.extend_from_slice(payload);
  raw
}

#[test]
fn depth_limit_rejects_deep_json_and_binary_without_stack_overflow() {
  let ok_64 = format!(
    "{}{}",
    "[".repeat(MAX_JSON_DEPTH),
    "]".repeat(MAX_JSON_DEPTH)
  );
  let doc_64 = match JsonbDoc::from_json_str(&ok_64) {
    Ok(doc) => doc,
    Err(err) => panic!("depth {MAX_JSON_DEPTH} should succeed: {err}"),
  };
  assert_eq!(doc_64.as_ref().depth(), MAX_JSON_DEPTH);

  let bad_65 = format!(
    "{}{}",
    "[".repeat(MAX_JSON_DEPTH + 1),
    "]".repeat(MAX_JSON_DEPTH + 1)
  );
  assert_eq!(
    JsonbDoc::from_json_str(&bad_65),
    Err(JsonbError::DepthExceeded)
  );

  for depth in [1_000_usize, 10_000_usize] {
    let deep_arr = format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    assert_eq!(
      JsonbDoc::from_json_str(&deep_arr),
      Err(JsonbError::DepthExceeded)
    );

    let deep_obj = format!("{{\"a\":{}}}", "{\"a\":".repeat(depth - 1))
      .replace("{\"a\":}", "{\"a\":1}")
      + &"}".repeat(depth - 1);
    assert_eq!(
      JsonbDoc::from_json_str(&deep_obj),
      Err(JsonbError::DepthExceeded)
    );

    let deep_bin = build_deep_binary_array(depth);
    assert_eq!(
      JsonbRef::try_from_bytes(&deep_bin).unwrap_err(),
      JsonbError::DepthExceeded
    );
    assert_eq!(
      JsonbDoc::from_vec(deep_bin.clone()),
      Err(JsonbError::DepthExceeded)
    );
    assert_eq!(
      render_raw_to_string(&deep_bin),
      Err(JsonbError::DepthExceeded)
    );
  }
}

#[test]
fn embedded_jsonb_respects_remaining_depth() {
  let deep = format!(
    "{}{}",
    "[".repeat(MAX_JSON_DEPTH),
    "]".repeat(MAX_JSON_DEPTH)
  );
  let Ok(deep_doc) = JsonbDoc::from_json_str(&deep) else {
    panic!("depth {MAX_JSON_DEPTH} should build");
  };
  let err = build_array_with(1, |_, out, depth| {
    write_embedded_jsonb(deep_doc.as_ref(), out, depth)
  });
  assert_eq!(err, Err(JsonbError::DepthExceeded));

  let Ok(shallow) = JsonbDoc::from_json_str("[[1]]") else {
    panic!("shallow doc should build");
  };
  let Ok(wrapped) = build_array_with(1, |_, out, depth| {
    write_embedded_jsonb(shallow.as_ref(), out, depth)
  }) else {
    panic!("shallow embed should succeed");
  };
  assert_eq!(wrapped.to_json_string(), "[[[1]]]");
}

#[test]
fn count_and_offset_limits_reject_without_truncation() {
  let count_err = build_array_with(MAX_CONTAINER_COUNT + 1, |_, _, _| {
    Ok::<_, JsonbError>(JsonbTag::Null)
  });
  assert_eq!(count_err, Err(JsonbError::CountOverflow));

  // Allocate one zeroed OS-paged buffer once so `extend_from_slice` lowers to `memcpy`.
  let pad = vec![0_u8; MAX_CONTAINER_PAYLOAD + 1];

  let scalar_err = build_scalar_with(|out| {
    out.extend_from_slice(&pad);
    Ok::<_, JsonbError>(JsonbTag::String)
  });
  assert_eq!(scalar_err, Err(JsonbError::OffsetOverflow));

  let array_off_err = build_array_with(2, |idx, out, _| {
    if idx == 0 {
      out.extend_from_slice(&1_i64.to_le_bytes());
      Ok::<_, JsonbError>(JsonbTag::Int64)
    } else {
      out.extend_from_slice(&pad[..MAX_CONTAINER_PAYLOAD - 7]);
      Ok::<_, JsonbError>(JsonbTag::String)
    }
  });
  assert_eq!(array_off_err, Err(JsonbError::OffsetOverflow));

  let obj_off_err = build_object_with([("a", 0_usize), ("b", 1)], |which, out, _| {
    if which == 0 {
      out.extend_from_slice(&1_i64.to_le_bytes());
      Ok::<_, JsonbError>(JsonbTag::Int64)
    } else {
      // Two 1-byte keys ("a", "b") plus an 8-byte Int64 already use 10 payload bytes.
      out.extend_from_slice(&pad[..MAX_CONTAINER_PAYLOAD - 9]);
      Ok::<_, JsonbError>(JsonbTag::String)
    }
  });
  assert_eq!(obj_off_err, Err(JsonbError::OffsetOverflow));
}

#[test]
fn binary_validation_rejects_corruption_and_render_never_swallows_errors() {
  let Ok(doc) = JsonbDoc::from_json_str(r#"{"a":[1,2,3]}"#) else {
    panic!("valid json should build");
  };
  let raw = doc.as_bytes();
  assert!(JsonbRef::try_from_bytes(&raw[..raw.len() - 1]).is_err());

  let mut trailing = raw.to_vec();
  trailing.push(0);
  assert!(JsonbRef::try_from_bytes(&trailing).is_err());
  assert!(render_raw_to_string(&trailing).is_err());

  // Nested scalar wrapper is malformed.
  let block = scalar_container_block(7);
  let mut nested_scalar = vec![JSONB_BIN_MAGIC];
  nested_scalar.extend_from_slice(&((KIND_ARRAY << KIND_SHIFT) | 1).to_le_bytes());
  let block_len = u32::try_from(block.len()).unwrap_or(0);
  nested_scalar.extend_from_slice(&((TAG_CONTAINER << TAG_SHIFT) | block_len).to_le_bytes());
  nested_scalar.extend_from_slice(&block);
  assert!(JsonbRef::from_bytes(&nested_scalar).is_none());
  assert!(render_raw_to_string(&nested_scalar).is_err());

  // Unsorted object keys ("bb" before "a") must be rejected.
  let mut unsorted_obj = vec![JSONB_BIN_MAGIC];
  unsorted_obj.extend_from_slice(&((KIND_OBJECT << KIND_SHIFT) | 2).to_le_bytes());
  unsorted_obj.extend_from_slice(&((TAG_STRING << TAG_SHIFT) | 2).to_le_bytes());
  unsorted_obj.extend_from_slice(&((TAG_STRING << TAG_SHIFT) | 3).to_le_bytes());
  unsorted_obj.extend_from_slice(&((TAG_INT64 << TAG_SHIFT) | 11).to_le_bytes());
  unsorted_obj.extend_from_slice(&((TAG_INT64 << TAG_SHIFT) | 19).to_le_bytes());
  unsorted_obj.extend_from_slice(b"bba");
  unsorted_obj.extend_from_slice(&1_i64.to_le_bytes());
  unsorted_obj.extend_from_slice(&2_i64.to_le_bytes());
  assert!(JsonbRef::from_bytes(&unsorted_obj).is_none());
  assert!(render_raw_to_string(&unsorted_obj).is_err());

  // Invalid UTF-8 in string payload must be rejected cleanly.
  let mut bad_utf8 = vec![JSONB_BIN_MAGIC];
  bad_utf8.extend_from_slice(&((KIND_SCALAR << KIND_SHIFT) | 1).to_le_bytes());
  bad_utf8.extend_from_slice(&((TAG_STRING << TAG_SHIFT) | 2).to_le_bytes());
  bad_utf8.extend_from_slice(&[0xff, 0xfe]);
  assert!(render_raw_to_string(&bad_utf8).is_err());
}

#[test]
fn number_scalar_requires_valid_json_token_and_rejects_raw_magic() {
  for valid in [b"0".as_slice(), b"-0", b"1.5e+10", b"12.25E-3"] {
    let raw = number_scalar_doc(valid);
    let Ok(parsed) = JsonbRef::try_from_bytes(&raw) else {
      panic!("valid number {valid:?} should validate");
    };
    assert_eq!(parsed.kind(), JsonbKind::Number);
  }
  for invalid in [b"01".as_slice(), b"+1", b"1 2", b"1.", b".5", b"1e", b"1e+"] {
    assert!(JsonbRef::from_bytes(&number_scalar_doc(invalid)).is_none());
  }

  // Client text starting with `JSONB_BIN_MAGIC` is never treated as binary.
  assert!(matches!(
    JsonbDoc::from_json_bytes(b"\x01\x00\x00\x00\x40GARBAGE"),
    Err(JsonbError::InvalidText(_))
  ));
}
