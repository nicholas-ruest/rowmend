//! JSON array-of-objects reader. Nested values are refused rather than flattened.
#![forbid(unsafe_code)]

use rm_value::{Dec, Table, TableError, Value, MAX_BYTES};
use serde::de::{Deserialize, Deserializer, Error, MapAccess, Visitor};
use serde_json::Value as Json;
use std::collections::BTreeMap;

/// An object that refuses a repeated key instead of keeping the last one.
struct Flat {
    keys: Vec<String>,
    values: BTreeMap<String, Json>,
}

impl<'de> Deserialize<'de> for Flat {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Flat, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Flat;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Flat, A::Error> {
                let mut flat = Flat {
                    keys: Vec::new(),
                    values: BTreeMap::new(),
                };
                while let Some((k, v)) = map.next_entry::<String, Json>()? {
                    if flat.values.insert(k.clone(), v).is_some() {
                        return Err(A::Error::custom(format!("repeated key {k:?}")));
                    }
                    flat.keys.push(k);
                }
                Ok(flat)
            }
        }
        d.deserialize_map(V)
    }
}

/// Why a JSON export was refused.
#[derive(Debug, thiserror::Error)]
pub enum JsonError {
    /// Input larger than the byte bound.
    #[error("JSON is larger than the byte limit")]
    TooLarge,
    /// Not valid JSON.
    #[error("invalid JSON: {0}")]
    Syntax(String),
    /// Valid JSON of the wrong shape.
    #[error("expected a flat array of objects: {0}")]
    Shape(String),
    /// Table validation failed.
    #[error(transparent)]
    Table(#[from] TableError),
}

fn scalar(v: &Json, at: &str) -> Result<Value, JsonError> {
    Ok(match v {
        Json::Null => Value::Null,
        Json::Bool(b) => Value::Bool(*b),
        Json::String(s) if s.is_empty() => Value::Null,
        Json::String(s) => Value::Text(s.clone()),
        Json::Number(n) => Value::Num(Dec::parse(&n.to_string()).ok_or_else(|| {
            JsonError::Shape(format!("number {n} in {at} is not exact to 4 places"))
        })?),
        _ => return Err(JsonError::Shape(format!("nested value in {at}"))),
    })
}

/// Parses `[{..}, ..]`; columns are the union of keys in first-seen order.
pub fn read(text: &str) -> Result<Table, JsonError> {
    if text.len() > MAX_BYTES {
        return Err(JsonError::TooLarge);
    }
    let items: Vec<Flat> = serde_json::from_str(text).map_err(|e| {
        if e.is_data() {
            JsonError::Shape(e.to_string())
        } else {
            JsonError::Syntax(e.to_string())
        }
    })?;
    let mut columns: Vec<String> = Vec::new();
    for item in &items {
        for k in &item.keys {
            if !columns.contains(k) {
                columns.push(k.clone());
                if columns.len() > rm_value::MAX_COLS {
                    return Err(TableError::TooLarge("column").into());
                }
            }
        }
    }
    let mut rows = Vec::with_capacity(items.len().min(rm_value::MAX_ROWS));
    for item in &items {
        let row = columns
            .iter()
            .map(|c| item.values.get(c).map_or(Ok(Value::Null), |v| scalar(v, c)))
            .collect::<Result<Vec<_>, _>>()?;
        rows.push(row);
    }
    Ok(Table::new(columns, rows)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn union_of_keys_becomes_columns() {
        let t = read(r#"[{"id":1,"a":"x"},{"id":2,"b":true}]"#).unwrap();
        assert_eq!(t.columns.len(), 3);
        assert_eq!(t.rows[0][2], Value::Null);
    }
    #[test]
    fn strings_stay_strings() {
        let t = read(r#"[{"a":"1.50","b":"true"}]"#).unwrap();
        assert_eq!(t.rows[0][0], Value::Text("1.50".into()));
        assert_eq!(t.rows[0][1], Value::Text("true".into()));
    }
    #[test]
    fn nested_and_inexact_values_are_refused() {
        assert!(matches!(
            read(r#"[{"id":1,"d":5,"d":7}]"#),
            Err(JsonError::Shape(_))
        ));
        assert!(matches!(read(r#"[{"a":{}}]"#), Err(JsonError::Shape(_))));
        assert!(matches!(
            read(r#"[{"a":0.123456}]"#),
            Err(JsonError::Shape(_))
        ));
        assert!(matches!(read("[{"), Err(JsonError::Syntax(_))));
    }
}
