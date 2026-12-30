//! Cutover checks: the numbers that must be right before a migration is accepted.
//!
//! One per line:
//! `count [where F] [by C]`, `sum C [where F] [by C]`, `max C [where F] [by C]`,
//! `distinct C [where F]`, `top N C [where F]`. `F` is `col op literal [and ...]`
//! with `=`, `!=`, `>`, `>=`, `<`, `<=`.
#![forbid(unsafe_code)]

mod eval;
mod parse;

pub use eval::{evaluate, Answer};
pub use parse::{parse, CheckError};

use rm_value::Value;
use serde::{Deserialize, Serialize};

/// Comparison operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Greater.
    Gt,
    /// Greater or equal.
    Ge,
    /// Less.
    Lt,
    /// Less or equal.
    Le,
}

/// One filter term over a column index.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    /// Column index.
    pub column: usize,
    /// Operator.
    pub op: Op,
    /// Literal.
    pub value: Value,
}

impl Filter {
    /// Evaluates against a concrete value. Ordering across types is false.
    pub fn holds(&self, v: &Value) -> bool {
        let comparable = matches!(
            (v, &self.value),
            (Value::Num(_), Value::Num(_)) | (Value::Text(_), Value::Text(_))
        );
        match self.op {
            Op::Eq => v == &self.value,
            Op::Ne => v != &self.value,
            Op::Gt => comparable && v > &self.value,
            Op::Ge => comparable && v >= &self.value,
            Op::Lt => comparable && v < &self.value,
            Op::Le => comparable && v <= &self.value,
        }
    }
}

/// Aggregate kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// Row count.
    Count,
    /// Sum of a numeric column.
    Sum(usize),
    /// Maximum of a numeric column.
    Max(usize),
    /// Set of values.
    Distinct(usize),
    /// Largest N rows by a numeric column.
    Top(usize, usize),
}

/// A parsed cutover check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    /// Original text.
    pub text: String,
    /// Aggregate.
    pub kind: Kind,
    /// Conjunctive filter.
    pub filters: Vec<Filter>,
    /// Grouping column.
    pub by: Option<usize>,
}

impl Check {
    /// Every column whose value can influence the answer.
    pub fn reads(&self) -> Vec<usize> {
        let mut c: Vec<usize> = self.filters.iter().map(|f| f.column).collect();
        c.extend(self.by);
        match self.kind {
            Kind::Sum(x) | Kind::Max(x) | Kind::Distinct(x) | Kind::Top(_, x) => c.push(x),
            Kind::Count => {}
        }
        c.sort_unstable();
        c.dedup();
        c
    }

    /// What one concrete, present row contributes: `(group, measure)`.
    pub fn contribution(&self, row: &[&Value]) -> Option<(Value, Value)> {
        if !self.filters.iter().all(|f| f.holds(row[f.column])) {
            return None;
        }
        let group = self.by.map_or(Value::Null, |c| row[c].clone());
        let measure = match self.kind {
            Kind::Count => Value::Null,
            Kind::Distinct(c) => row[c].clone(),
            Kind::Sum(c) | Kind::Max(c) | Kind::Top(_, c) => match row[c] {
                Value::Num(d) => Value::Num(*d),
                _ => return None,
            },
        };
        Some((group, measure))
    }
}
