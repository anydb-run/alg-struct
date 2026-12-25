use core::cmp::Ordering;

use jsonb_doc::{
  JsonbDoc, JsonbError, cmp_decimal_text, jsonb_insert, jsonb_set, jsonb_strip_nulls,
  write_canonical_decimal_text,
};

fn canonical_key(text: &str) -> Result<Vec<u8>, JsonbError> {
  let doc = JsonbDoc::from_json_str(text)?;
  let mut out = Vec::new();
  doc.as_ref().write_canonical_key(&mut out);
  Ok(out)
}

#[test]
fn ordering_and_canonical_key_equivalence() -> Result<(), JsonbError> {
  let equal_pair_li = [
    ("1", "1.0"),
    ("1.00", "1"),
    ("-0", "0"),
    ("-0.0", "0.00"),
    ("1e999999", "10e999998"),
    (
      "[-1e99999999999999999999999999999999999999]",
      "[-10e99999999999999999999999999999999999998]",
    ),
    (
      r#"[1, {"a": 1.0, "b": [2]}]"#,
      r#"[1.00, {"b": [2.0], "a": 1}]"#,
    ),
    (r#"{"x": -0, "y": [1e2]}"#, r#"{"y": [100.0], "x": 0.0}"#),
  ];
  for (left, right) in equal_pair_li {
    let left_doc = JsonbDoc::from_json_str(left)?;
    let right_doc = JsonbDoc::from_json_str(right)?;
    assert_eq!(left_doc, right_doc, "{left} vs {right}");
    assert_eq!(
      canonical_key(left)?,
      canonical_key(right)?,
      "{left} vs {right}"
    );
  }

  let distinct_pair_li = [
    ("1", r#""1""#),
    ("true", r#""true""#),
    ("null", r#""null""#),
    (r#"{"a": 1}"#, r#"{"a": "1"}"#),
    ("[1]", "[1, 0]"),
    (r#"{"a": 1}"#, r#"{"a": 1, "b": null}"#),
  ];
  for (left, right) in distinct_pair_li {
    assert_ne!(
      canonical_key(left)?,
      canonical_key(right)?,
      "{left} vs {right}"
    );
  }

  // Structural rank: null < string < number < bool < array < object.
  let ordered = [
    JsonbDoc::from_json_str("null")?,
    JsonbDoc::from_json_str(r#""z""#)?,
    JsonbDoc::from_json_str("-1e50")?,
    JsonbDoc::from_json_str("100")?,
    JsonbDoc::from_json_str("false")?,
    JsonbDoc::from_json_str("true")?,
    JsonbDoc::from_json_str("[1]")?,
    JsonbDoc::from_json_str(r#"{"b":1}"#)?,
    JsonbDoc::from_json_str(r#"{"aa":1}"#)?,
  ];
  for pair in ordered.windows(2) {
    assert!(
      pair[0] < pair[1],
      "{} < {}",
      pair[0].to_json_string(),
      pair[1].to_json_string()
    );
  }

  assert_eq!(cmp_decimal_text(b"1.50", b"15e-1"), Ordering::Equal);
  assert_eq!(cmp_decimal_text(b"-10", b"-2"), Ordering::Less);

  let mut canon = Vec::new();
  write_canonical_decimal_text(b"10e999998", &mut canon);
  assert_eq!(canon, b"1e999999");
  Ok(())
}

#[test]
fn large_array_containment_indexed_branch() -> Result<(), JsonbError> {
  let mut left_li: Vec<String> = (0..300).map(|value| value.to_string()).collect();
  left_li.extend(
    [
      r#""alpha""#,
      "true",
      "false",
      "null",
      r#"{"k":1}"#,
      "[1,2]",
      "1e50000",
      "1.0",
    ]
    .map(str::to_owned),
  );
  let left = JsonbDoc::from_json_str(&format!("[{}]", left_li.join(",")))?;

  let needle_li = [
    "0",
    "31",
    "287",
    "1.0",
    "10e49999",
    r#""alpha""#,
    "true",
    "false",
    "null",
    r#"{"k":1.0}"#,
    "[1,2]",
    "[1.0,2.0]",
    r#"{"k":1}"#,
    "6",
    "100",
    "150",
    "200",
    "291",
    "42",
    "84",
  ];
  let needle = JsonbDoc::from_json_str(&format!("[{}]", needle_li.join(",")))?;
  assert!(left.as_ref().contains(needle.as_ref()));

  let miss_str_null = JsonbDoc::from_json_str(r#"["null"]"#)?;
  assert!(!left.as_ref().contains(miss_str_null.as_ref()));
  let miss_str_num = JsonbDoc::from_json_str(r#"["1"]"#)?;
  assert!(!left.as_ref().contains(miss_str_num.as_ref()));
  let miss_val = JsonbDoc::from_json_str(r#"["alpha",9999]"#)?;
  assert!(!left.as_ref().contains(miss_val.as_ref()));
  Ok(())
}

#[test]
fn set_insert_and_strip_nulls() -> Result<(), JsonbError> {
  let obj = JsonbDoc::from_json_str(r#"{"a":1}"#)?;
  let patch = JsonbDoc::from_json_str("2")?;

  assert_eq!(
    jsonb_set(obj.as_ref(), &[], patch.as_ref(), true)?.to_json_string(),
    r#"{"a":1}"#
  );
  assert_eq!(
    jsonb_set(obj.as_ref(), &["b", "c"], patch.as_ref(), true)?.to_json_string(),
    r#"{"a":1}"#
  );

  let arr = JsonbDoc::from_json_str("[10,20]")?;
  assert_eq!(
    jsonb_set(arr.as_ref(), &["5"], patch.as_ref(), true)?.to_json_string(),
    "[10,20,2]"
  );
  assert_eq!(
    jsonb_set(arr.as_ref(), &["-5"], patch.as_ref(), true)?.to_json_string(),
    "[2,10,20]"
  );
  assert_eq!(
    jsonb_set(arr.as_ref(), &["5"], patch.as_ref(), false)?.to_json_string(),
    "[10,20]"
  );

  assert_eq!(
    jsonb_insert(obj.as_ref(), &["a"], patch.as_ref(), false),
    Err(JsonbError::InvalidParameter("cannot replace existing key"))
  );
  assert_eq!(
    jsonb_insert(arr.as_ref(), &["-5"], patch.as_ref(), true)?.to_json_string(),
    "[2,10,20]"
  );
  assert_eq!(
    jsonb_insert(arr.as_ref(), &["0"], patch.as_ref(), false)?.to_json_string(),
    "[2,10,20]"
  );
  assert_eq!(
    jsonb_insert(arr.as_ref(), &["0"], patch.as_ref(), true)?.to_json_string(),
    "[10,2,20]"
  );

  let with_nulls = JsonbDoc::from_json_str(r#"{"a":1,"b":null,"c":[1,null,{"d":null,"e":2}]}"#)?;
  assert_eq!(
    jsonb_strip_nulls(with_nulls.as_ref(), false)?.to_json_string(),
    r#"{"a":1,"c":[1,null,{"e":2}]}"#
  );
  assert_eq!(
    jsonb_strip_nulls(with_nulls.as_ref(), true)?.to_json_string(),
    r#"{"a":1,"c":[1,{"e":2}]}"#
  );
  Ok(())
}
