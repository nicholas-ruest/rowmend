//! Writers for the migrated table: CSV, JSON and Amazon Ion text.
#![forbid(unsafe_code)]

use ion_rs::Element;
use rm_patch::Output;
use rm_value::Value;

/// Why an export could not be produced.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    /// Serialization failed or did not read back.
    #[error("export failed verification: {0}")]
    Verify(String),
}

fn quoted(s: &str) -> String {
    if s.contains(['"', ',', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_owned()
    }
}

/// RFC 4180 CSV. Values are written exactly; spreadsheet formulas are not rewritten.
pub fn csv(o: &Output) -> String {
    let line = |cells: Vec<String>| cells.join(",") + "\r\n";
    let mut s = line(o.columns.iter().map(|c| quoted(c)).collect());
    for (_, row) in &o.rows {
        s += &line(row.iter().map(|v| quoted(&v.render())).collect());
    }
    s
}

fn object(o: &Output, row: &[Value], number: impl Fn(String) -> String) -> String {
    let fields: Vec<String> = o
        .columns
        .iter()
        .zip(row)
        .map(|(c, v)| {
            let value = match v {
                Value::Null => "null".to_owned(),
                Value::Bool(b) => b.to_string(),
                Value::Num(d) => number(d.to_string()),
                Value::Text(t) => serde_json::Value::from(t.as_str()).to_string(),
            };
            format!("{}:{value}", serde_json::Value::from(c.as_str()))
        })
        .collect();
    format!("{{{}}}", fields.join(","))
}

/// Flat JSON array.
pub fn json(o: &Output) -> String {
    let rows: Vec<String> = o.rows.iter().map(|r| object(o, &r.1, |n| n)).collect();
    format!("[\n{}\n]\n", rows.join(",\n"))
}

/// Ion text with decimals preserved as decimals, verified by reading it back.
pub fn ion(o: &Output) -> Result<String, ExportError> {
    let text: String = o
        .rows
        .iter()
        .map(|r| {
            object(
                o,
                &r.1,
                |n| if n.contains('.') { n } else { format!("{n}.") },
            ) + "\n"
        })
        .collect();
    let back =
        Element::read_all(text.as_bytes()).map_err(|e| ExportError::Verify(e.to_string()))?;
    if back.len() != o.rows.len() {
        return Err(ExportError::Verify("row count changed".into()));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_quote_and_type_values() {
        let o = Output {
            columns: vec!["a b".into(), "n".into()],
            rows: vec![(
                "k".into(),
                vec![Value::Text("x,\"y\"".into()), Value::infer("12.50")],
            )],
            defaulted: vec![],
        };
        assert_eq!(csv(&o), "a b,n\r\n\"x,\"\"y\"\"\",12.5\r\n");
        assert!(json(&o).contains("\"n\":12.5"));
        assert!(ion(&o).unwrap().contains("12.5"));
    }
}
