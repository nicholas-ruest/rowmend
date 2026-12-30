//! User-authored resolution rules in Starlark (facebook/starlark-rust).
//!
//! A rule file defines `resolve(key, column, sides)` returning `"left"`, `"right"`,
//! `"base"` or `None`. `sides` is a dict of side name to value. Rules only *propose*:
//! each proposal still passes the resolution aggregate. Execution is bounded by
//! tick, heap and call-stack limits, and Starlark has no file, network or clock access.
#![forbid(unsafe_code)]

use rm_merge::{Cell, Merged, Side};
use rm_value::Value;
use starlark::environment::{Globals, Module};
use starlark::eval::Evaluator;
use starlark::syntax::{AstModule, Dialect};
use starlark::values::dict::AllocDict;

/// Why a rule file was refused. No proposal is applied on any error.
#[derive(Debug, thiserror::Error)]
pub enum PolicyError {
    /// Source too large.
    #[error("rule file is larger than 8 KiB")]
    TooLarge,
    /// Starlark parse or evaluation failure, including exceeded limits.
    #[error("rule error: {0}")]
    Starlark(String),
    /// `resolve` returned something unexpected.
    #[error("resolve() returned {0}; expected \"left\", \"right\", \"base\" or None")]
    Verdict(String),
}

/// A proposed decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    /// Row key.
    pub key: String,
    /// Column, or `None` for row presence.
    pub column: Option<String>,
    /// Candidate value proposed.
    pub value: Value,
}

fn err(e: impl std::fmt::Display) -> PolicyError {
    PolicyError::Starlark(e.to_string().chars().take(400).collect())
}

/// Runs `resolve` over every open cell of the merge.
pub fn propose(source: &str, merged: &Merged) -> Result<Vec<Proposal>, PolicyError> {
    if source.len() > 8 * 1024 {
        return Err(PolicyError::TooLarge);
    }
    let ast = AstModule::parse("rules.star", source.to_owned(), &Dialect::Standard).map_err(err)?;
    let globals = Globals::standard();
    Module::with_temp_heap(|module| {
        let mut eval = Evaluator::new(&module);
        eval.set_max_callstack_size(32).map_err(err)?;
        eval.set_max_tick_count(2_000_000).map_err(err)?;
        eval.set_max_heap_size(32 * 1024 * 1024).map_err(err)?;
        eval.eval_module(ast, &globals).map_err(err)?;
        let Some(resolve) = module.get("resolve") else {
            return Err(PolicyError::Starlark(
                "define resolve(key, column, sides)".into(),
            ));
        };
        let mut out = Vec::new();
        for row in &merged.rows {
            let cells = std::iter::once((None, &row.presence)).chain(
                merged
                    .columns
                    .iter()
                    .zip(&row.cells)
                    .map(|(c, x)| (Some(c), x)),
            );
            for (column, cell) in cells {
                let Cell::Open(candidates) = cell else {
                    continue;
                };
                let heap = eval.heap();
                let sides: Vec<(&str, starlark::values::Value)> = candidates
                    .iter()
                    .flat_map(|c| c.sides.iter().map(move |s| (s, &c.value)))
                    .map(|(s, v)| {
                        let value = match v {
                            Value::Null => starlark::values::Value::new_none(),
                            Value::Bool(b) => starlark::values::Value::new_bool(*b),
                            Value::Num(d) if d.0 % 10_000 == 0 => heap.alloc(d.0 / 10_000),
                            Value::Num(d) => heap.alloc(d.0 as f64 / 10_000.0),
                            Value::Text(t) => heap.alloc(t.as_str()),
                        };
                        (side_name(*s), value)
                    })
                    .collect();
                let args = [
                    heap.alloc(row.key.as_str()),
                    heap.alloc(column.map_or("__row__", String::as_str)),
                    heap.alloc(AllocDict(sides)),
                ];
                let verdict = eval.eval_function(resolve, &args, &[]).map_err(err)?;
                if verdict.is_none() {
                    continue;
                }
                let want = verdict.unpack_str().unwrap_or("");
                let side = [Side::Base, Side::Left, Side::Right]
                    .into_iter()
                    .find(|s| side_name(*s) == want)
                    .ok_or_else(|| {
                        PolicyError::Verdict(verdict.to_repr().chars().take(60).collect())
                    })?;
                if let Some(c) = candidates.iter().find(|c| c.sides.contains(&side)) {
                    out.push(Proposal {
                        key: row.key.clone(),
                        column: column.cloned(),
                        value: c.value.clone(),
                    });
                }
            }
        }
        Ok(out)
    })
}

fn side_name(s: Side) -> &'static str {
    match s {
        Side::Base => "base",
        Side::Left => "left",
        Side::Right => "right",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rm_merge::{Candidate, Row};

    fn merged() -> Merged {
        let c = |v: &str, s| Candidate {
            value: Value::infer(v),
            sides: vec![s],
        };
        Merged {
            columns: vec!["email".into()],
            rows: vec![Row {
                key: "a".into(),
                presence: Cell::Settled(Value::Bool(true)),
                cells: vec![Cell::Open(vec![
                    c("x@old", Side::Left),
                    c("x@new", Side::Right),
                ])],
            }],
        }
    }

    #[test]
    fn proposes_a_held_candidate() {
        let p = propose("def resolve(key, column, sides):\n  return \"right\" if column == \"email\" else None\n", &merged()).unwrap();
        assert_eq!(p[0].value, Value::Text("x@new".into()));
    }

    #[test]
    fn hostile_or_wrong_rules_are_refused() {
        let spin = "def resolve(k, c, s):\n  for i in range(1000000000):\n    pass\n";
        assert!(matches!(
            propose(spin, &merged()),
            Err(PolicyError::Starlark(_))
        ));
        assert!(matches!(
            propose("def resolve(k, c, s): return 7", &merged()),
            Err(PolicyError::Verdict(_))
        ));
        assert!(propose("load('x', 'y')", &merged()).is_err());
        assert!(propose("x = 1", &merged()).is_err());
    }
}
