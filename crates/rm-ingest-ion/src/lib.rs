//! Anti-corruption layer for Amazon Ion exports (text or binary) via ion-rs.
#![forbid(unsafe_code)]

use ion_rs::{Element, IonType};
use rm_value::{Dec, Table, TableError, Value, MAX_BYTES, MAX_COLS, MAX_ROWS};

/// Why an Ion export was refused.
#[derive(Debug, thiserror::Error)]
pub enum IonError {
    /// Input larger than the byte bound.
    #[error("Ion is larger than the byte limit")]
    TooLarge,
    /// ion-rs rejected the stream.
    #[error("invalid Ion: {0}")]
    Syntax(String),
    /// Not a stream of flat structs.
    #[error("expected flat structs: {0}")]
    Shape(String),
    /// Table validation failed.
    #[error(transparent)]
    Table(#[from] TableError),
}

fn scalar(e: &Element, at: &str) -> Result<Value, IonError> {
    let bad = || IonError::Shape(format!("unsupported or inexact value in {at}"));
    if e.is_null() {
        return Ok(Value::Null);
    }
    Ok(match e.ion_type() {
        IonType::Bool => Value::Bool(e.as_bool().ok_or_else(bad)?),
        IonType::Int => {
            let n = e.as_i64().ok_or_else(bad)?;
            Value::Num(Dec::parse(&n.to_string()).ok_or_else(bad)?)
        }
        IonType::Decimal => {
            let d = e.as_decimal().ok_or_else(bad)?;
            Value::Num(plain_decimal(&d.to_string()).ok_or_else(bad)?)
        }
        IonType::String | IonType::Symbol => match e.as_text().ok_or_else(bad)? {
            "" => Value::Null,
            s => Value::Text(s.to_owned()),
        },
        IonType::Timestamp => Value::Text(e.to_string()),
        _ => return Err(bad()),
    })
}

/// Converts Ion decimal text (`12.50`, `125d-1`, `3.`) without rounding.
fn plain_decimal(s: &str) -> Option<Dec> {
    let (coef, exp) = match s.split_once(['d', 'D']) {
        Some((c, e)) => (c, e.parse::<i32>().ok()?),
        None => (s, 0),
    };
    let (neg, coef) = coef.strip_prefix('-').map_or((false, coef), |c| (true, c));
    let (int, frac) = coef.split_once('.').unwrap_or((coef, ""));
    let digits = format!("{int}{frac}");
    let shift = exp
        .checked_sub(i32::try_from(frac.len()).ok()?)?
        .checked_add(4)?;
    if !(-40..=20).contains(&shift) || digits.len() > 40 {
        return None;
    }
    let mut n: i128 = digits.parse().ok()?;
    for _ in 0..shift.max(0) {
        n = n.checked_mul(10)?;
    }
    for _ in 0..(-shift).max(0) {
        if n % 10 != 0 {
            return None;
        }
        n /= 10;
    }
    i64::try_from(if neg { -n } else { n }).ok().map(Dec)
}

/// Reads top-level structs, or a single list of structs.
pub fn read(bytes: &[u8]) -> Result<Table, IonError> {
    if bytes.len() > MAX_BYTES {
        return Err(IonError::TooLarge);
    }
    let seq = Element::read_all(bytes).map_err(|e| IonError::Syntax(e.to_string()))?;
    let mut items: Vec<&Element> = seq.iter().collect();
    if items.len() == 1 && items[0].ion_type() == IonType::List {
        items = items[0]
            .as_sequence()
            .map(|s| s.iter().collect())
            .unwrap_or_default();
    }
    if items.len() > MAX_ROWS {
        return Err(TableError::TooLarge("row").into());
    }
    let mut columns: Vec<String> = Vec::new();
    let mut structs = Vec::new();
    for item in items {
        let s = item
            .as_struct()
            .ok_or_else(|| IonError::Shape("value is not a struct".into()))?;
        let mut fields: Vec<(String, Value)> = Vec::new();
        for (name, value) in s.fields() {
            let name = name
                .text()
                .ok_or_else(|| IonError::Shape("field name has no text".into()))?;
            if fields.iter().any(|f| f.0 == name) {
                return Err(IonError::Shape(format!("repeated field {name}")));
            }
            if !columns.iter().any(|c| c == name) {
                if columns.len() >= MAX_COLS {
                    return Err(TableError::TooLarge("column").into());
                }
                columns.push(name.to_owned());
            }
            fields.push((name.to_owned(), scalar(value, name)?));
        }
        structs.push(fields);
    }
    let rows = structs
        .into_iter()
        .map(|f| {
            columns
                .iter()
                .map(|c| {
                    f.iter()
                        .find(|x| &x.0 == c)
                        .map_or(Value::Null, |x| x.1.clone())
                })
                .collect()
        })
        .collect();
    Ok(Table::new(columns, rows)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_typed_ion_without_rounding() {
        let t = read(b"{id: 1, amount: 12.50, at: 2026-12-01T}\n{id: 2, amount: 3d2}").unwrap();
        assert_eq!(t.rows[0][1].render(), "12.5");
        assert_eq!(t.rows[1][1].render(), "300");
    }
    #[test]
    fn rejects_nested_repeated_and_broken() {
        assert!(matches!(read(b"{a: [1]}"), Err(IonError::Shape(_))));
        assert!(matches!(read(b"{a: 1, a: 2}"), Err(IonError::Shape(_))));
        assert!(matches!(read(b"{a: "), Err(IonError::Syntax(_))));
        assert!(read(b"{a: 0.00001}").is_err());
    }
}
