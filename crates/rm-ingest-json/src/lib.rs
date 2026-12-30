//! JSON array-of-objects reader. Nested values are refused rather than flattened.
#![forbid(unsafe_code)]

use rm_value::{Dec, Table, TableError, Value, MAX_BYTES};
use serde_json::Value as Json;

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
        Json::String(s) => Value::infer(s),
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
    let doc: Json = serde_json::from_str(text).map_err(|e| JsonError::Syntax(e.to_string()))?;
    let items = doc
        .as_array()
        .ok_or_else(|| JsonError::Shape("top level is not an array".into()))?;
    let mut columns: Vec<String> = Vec::new();
    for item in items {
        let obj = item
            .as_object()
            .ok_or_else(|| JsonError::Shape("element is not an object".into()))?;
        for k in obj.keys() {
            if !columns.contains(k) {
                columns.push(k.clone());
                if columns.len() > rm_value::MAX_COLS {
                    return Err(TableError::TooLarge("column").into());
                }
            }
        }
    }
    let mut rows = Vec::with_capacity(items.len().min(rm_value::MAX_ROWS));
    for item in items {
        let row = columns
            .iter()
            .map(|c| item.get(c).map_or(Ok(Value::Null), |v| scalar(v, c)))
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
    fn nested_and_inexact_values_are_refused() {
        assert!(matches!(read(r#"[{"a":{}}]"#), Err(JsonError::Shape(_))));
        assert!(matches!(
            read(r#"[{"a":0.123456}]"#),
            Err(JsonError::Shape(_))
        ));
        assert!(matches!(read("{"), Err(JsonError::Syntax(_))));
    }
}
