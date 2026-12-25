//! JSONB structural total ordering without external decimal crate dependencies.

use core::cmp::Ordering;

use itoa::Buffer;

use crate::{
  JsonbKind, MAX_JSON_DEPTH, TAG_INT64, TAG_NULL, TAG_NUMBER, cmp_key_bytes,
  num_cmp::cmp_decimal_text,
  reader::{JsonbContainer, JsonbRef, JsonbValRef},
};

impl PartialEq for JsonbRef<'_> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.cmp(other) == Ordering::Equal
  }
}

impl Eq for JsonbRef<'_> {}

impl PartialOrd for JsonbRef<'_> {
  #[inline]
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl Ord for JsonbRef<'_> {
  #[inline]
  fn cmp(&self, other: &Self) -> Ordering {
    cmp_val(self.as_value(), other.as_value(), 0)
  }
}

impl PartialEq for JsonbContainer<'_> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.cmp(other) == Ordering::Equal
  }
}

impl Eq for JsonbContainer<'_> {}

impl PartialOrd for JsonbContainer<'_> {
  #[inline]
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl Ord for JsonbContainer<'_> {
  #[inline]
  fn cmp(&self, other: &Self) -> Ordering {
    cmp_val(self.as_value(), other.as_value(), 0)
  }
}

impl PartialEq for JsonbValRef<'_> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.cmp(other) == Ordering::Equal
  }
}

impl Eq for JsonbValRef<'_> {}

impl PartialOrd for JsonbValRef<'_> {
  #[inline]
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}

impl Ord for JsonbValRef<'_> {
  #[inline]
  fn cmp(&self, other: &Self) -> Ordering {
    cmp_val(*self, *other, 0)
  }
}

#[inline]
fn val_type_rank(val: JsonbValRef<'_>) -> u8 {
  match val.kind() {
    JsonbKind::Null => 0,
    JsonbKind::String => 1,
    JsonbKind::Number => 2,
    JsonbKind::Bool => 3,
    JsonbKind::Array => 4,
    JsonbKind::Object => 5,
  }
}

fn cmp_val(lhs: JsonbValRef<'_>, rhs: JsonbValRef<'_>, depth: usize) -> Ordering {
  if depth > MAX_JSON_DEPTH {
    return Ordering::Equal;
  }
  let rank_ord = val_type_rank(lhs).cmp(&val_type_rank(rhs));
  if rank_ord != Ordering::Equal {
    return rank_ord;
  }
  match (lhs.kind(), rhs.kind()) {
    (JsonbKind::Null, JsonbKind::Null) => Ordering::Equal,
    (JsonbKind::String, JsonbKind::String) => lhs.data.cmp(rhs.data),
    (JsonbKind::Number, JsonbKind::Number) => {
      if lhs.tag == TAG_INT64 && rhs.tag == TAG_INT64 {
        lhs.as_i64().cmp(&rhs.as_i64())
      } else {
        let (mut l_buf, mut r_buf) = (Buffer::new(), Buffer::new());
        let (Some(l_tok), Some(r_tok)) = (
          numeric_token(lhs, &mut l_buf),
          numeric_token(rhs, &mut r_buf),
        ) else {
          return Ordering::Equal;
        };
        cmp_decimal_text(l_tok, r_tok)
      }
    }
    (JsonbKind::Bool, JsonbKind::Bool) => lhs.as_bool().cmp(&rhs.as_bool()),
    (JsonbKind::Array, JsonbKind::Array) => {
      let (Some(la), Some(ra)) = (lhs.as_container(), rhs.as_container()) else {
        return Ordering::Equal;
      };
      let (_, l_cnt) = la.header();
      let (_, r_cnt) = ra.header();
      let len_ord = l_cnt.cmp(&r_cnt);
      if len_ord != Ordering::Equal {
        return len_ord;
      }
      for idx in 0..l_cnt {
        let ord = cmp_val(
          la.entry(idx).unwrap_or(JsonbValRef {
            tag: TAG_NULL,
            data: &[],
          }),
          ra.entry(idx).unwrap_or(JsonbValRef {
            tag: TAG_NULL,
            data: &[],
          }),
          depth + 1,
        );
        if ord != Ordering::Equal {
          return ord;
        }
      }
      Ordering::Equal
    }
    (JsonbKind::Object, JsonbKind::Object) => {
      let (Some(lo), Some(ro)) = (lhs.as_container(), rhs.as_container()) else {
        return Ordering::Equal;
      };
      let (_, l_cnt) = lo.header();
      let (_, r_cnt) = ro.header();
      let len_ord = l_cnt.cmp(&r_cnt);
      if len_ord != Ordering::Equal {
        return len_ord;
      }
      for idx in 0..l_cnt {
        let (Some((lk, lv)), Some((rk, rv))) = (lo.object_pair(idx), ro.object_pair(idx)) else {
          return Ordering::Equal;
        };
        let key_ord = cmp_key_bytes(lk.as_bytes(), rk.as_bytes());
        if key_ord != Ordering::Equal {
          return key_ord;
        }
        let val_ord = cmp_val(lv, rv, depth + 1);
        if val_ord != Ordering::Equal {
          return val_ord;
        }
      }
      Ordering::Equal
    }
    _ => Ordering::Equal,
  }
}

/// Renders a JSON number value as its decimal token bytes.
pub(crate) fn numeric_token<'a>(val: JsonbValRef<'a>, buf: &'a mut Buffer) -> Option<&'a [u8]> {
  match val.tag {
    TAG_INT64 => Some(buf.format(val.as_i64()?).as_bytes()),
    TAG_NUMBER => Some(val.data),
    _ => None,
  }
}
