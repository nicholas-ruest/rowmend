//! RFC 4180 CSV reader with explicit bounds. No silent repair.
#![forbid(unsafe_code)]

use rm_value::{Table, TableError, Value, MAX_BYTES, MAX_ROWS};

/// Why a CSV export was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum CsvError {
    /// Input larger than the byte bound.
    #[error("CSV is larger than the byte limit")]
    TooLarge,
    /// A quoted field never closed or had trailing text.
    #[error("malformed quoting near line {0}")]
    Quote(usize),
    /// Table validation failed.
    #[error(transparent)]
    Table(#[from] TableError),
}

fn records(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let mut out = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let (mut quoted, mut closed, mut line) = (false, false, 1usize);
    while let Some(c) = chars.next() {
        if c == '\n' {
            line += 1;
        }
        if quoted {
            if c != '"' {
                field.push(c);
            } else if chars.peek() == Some(&'"') {
                chars.next();
                field.push('"');
            } else {
                quoted = false;
                closed = true;
            }
            continue;
        }
        match c {
            '"' if field.is_empty() && !closed => quoted = true,
            '"' => return Err(CsvError::Quote(line)),
            ',' => {
                row.push(std::mem::take(&mut field));
                closed = false;
            }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                closed = false;
                out.push(std::mem::take(&mut row));
                if out.len() > MAX_ROWS + 1 {
                    return Err(TableError::TooLarge("row").into());
                }
            }
            _ if closed => return Err(CsvError::Quote(line)),
            _ => field.push(c),
        }
    }
    if quoted {
        return Err(CsvError::Quote(line));
    }
    if !field.is_empty() || !row.is_empty() || closed {
        row.push(field);
        out.push(row);
    }
    Ok(out)
}

/// Parses a CSV export with a header row.
pub fn read(text: &str) -> Result<Table, CsvError> {
    if text.len() > MAX_BYTES {
        return Err(CsvError::TooLarge);
    }
    let mut all = records(text.trim_start_matches('\u{feff}'))?.into_iter();
    let header = all
        .next()
        .ok_or_else(|| TableError::Header("empty file".into()))?;
    let rows = all
        .map(|r| r.iter().map(|s| Value::infer(s)).collect())
        .collect();
    Ok(Table::new(header, rows)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quotes_commas_and_newlines_round_trip() {
        let t = read("id,note\r\n1,\"a, \"\"b\"\"\nc\"\n").unwrap();
        assert_eq!(t.rows[0][1], Value::Text("a, \"b\"\nc".into()));
    }
    #[test]
    fn malformed_inputs_are_refused() {
        assert_eq!(read("a\n\"open"), Err(CsvError::Quote(2)));
        assert!(matches!(
            read("a,b\n1\n"),
            Err(CsvError::Table(TableError::Width(1)))
        ));
        assert!(read("").is_err());
    }
}
