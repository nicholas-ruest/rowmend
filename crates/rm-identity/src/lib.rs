//! Row identity: one stable key per row, never guessed.
#![forbid(unsafe_code)]

use rm_value::{Table, Value};
use std::collections::BTreeMap;

/// Why rows could not be identified.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum IdentityError {
    /// The key column is absent.
    #[error("key column {0:?} is missing from an export")]
    NoKey(String),
    /// A blank key.
    #[error("row {0} has an empty key")]
    Blank(usize),
    /// Two rows share a key.
    #[error("key {0:?} appears more than once")]
    Duplicate(String),
}

/// All rows of an export have distinct keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowsIdentified {
    /// Number of rows.
    pub rows: usize,
}

/// Rows indexed by key, preserving the source table.
#[derive(Clone, Debug)]
pub struct Indexed<'a> {
    /// The indexed export.
    pub table: &'a Table,
    /// Key text to row position, ordered by key.
    pub rows: BTreeMap<String, usize>,
    /// Name of the key column.
    pub key: &'a str,
}

impl<'a> Indexed<'a> {
    /// Indexes a table by `key`; duplicates and blanks are refused.
    pub fn new(table: &'a Table, key: &'a str) -> Result<Indexed<'a>, IdentityError> {
        let k = table
            .col(key)
            .ok_or_else(|| IdentityError::NoKey(key.to_owned()))?;
        let mut rows = BTreeMap::new();
        for (i, r) in table.rows.iter().enumerate() {
            if r[k] == Value::Null {
                return Err(IdentityError::Blank(i + 1));
            }
            let id = r[k].render();
            if rows.insert(id.clone(), i).is_some() {
                return Err(IdentityError::Duplicate(id));
            }
        }
        Ok(Indexed { table, rows, key })
    }

    /// Domain event: every row received a unique identity.
    pub fn identified(&self) -> RowsIdentified {
        RowsIdentified {
            rows: self.rows.len(),
        }
    }

    /// The value of `column` for `key`, if both exist.
    pub fn value(&self, key: &str, column: &str) -> Option<&Value> {
        Some(&self.table.rows[*self.rows.get(key)?][self.table.col(column)?])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_and_blank_keys_are_refused() {
        let t = |v: Vec<Value>| Table {
            columns: vec!["id".into()],
            rows: v.into_iter().map(|x| vec![x]).collect(),
        };
        let dup = t(vec![Value::infer("1"), Value::infer("1")]);
        assert_eq!(
            Indexed::new(&dup, "id").unwrap_err(),
            IdentityError::Duplicate("1".into())
        );
        let one = t(vec![Value::infer("1")]);
        assert_eq!(Indexed::new(&one, "id").unwrap().identified().rows, 1);
        let blank = t(vec![Value::Null]);
        assert_eq!(
            Indexed::new(&blank, "id").unwrap_err(),
            IdentityError::Blank(1)
        );
        assert!(Indexed::new(&blank, "nope").is_err());
    }
}
