//! Anti-corruption boundary between the merge and the change plan: rows are keyed and put
//! in the merged column order before `rm-cutover` sees them.

use crate::{read, refuse, Format, Refused, Source, Workspace};
use rm_cutover::{Plan, Rows};
use rm_merge::Side;
use rm_schema::Mapping;
use rm_value::{Table, Value};

fn rows(t: &Table, key: &str, columns: &[String]) -> Result<Rows, Refused> {
    let index = rm_identity::Indexed::new(t, key).map_err(refuse)?;
    Ok(index
        .rows
        .into_iter()
        .map(|(k, i)| {
            let cells = columns
                .iter()
                .map(|c| t.col(c).map_or(Value::Null, |x| t.rows[i][x].clone()))
                .collect();
            (k, cells)
        })
        .collect())
}

impl Workspace {
    /// The target has only the columns its own export carries.
    fn target_columns(&self, merged: &[String]) -> Vec<String> {
        merged
            .iter()
            .filter(|c| self.right.col(c).is_some())
            .cloned()
            .collect()
    }

    pub(crate) fn plan(&self) -> Result<Plan, Refused> {
        let output = rm_patch::materialize(&self.session.current(), Side::Right);
        let columns = self.target_columns(&output.columns);
        let at: Vec<usize> = columns
            .iter()
            .filter_map(|c| output.columns.iter().position(|x| x == c))
            .collect();
        let current = rows(&self.right, &self.inputs.key, &columns)?;
        let mapping = Mapping::parse(&self.inputs.mapping).map_err(refuse)?;
        let desired: Rows = output
            .rows
            .iter()
            .map(|(key, cells)| {
                let now = current.get(key);
                let cells = at
                    .iter()
                    .enumerate()
                    .map(|(i, &from)| match now.map(|r| &r[i]) {
                        // A declared equivalence is not a change to the target.
                        Some(have) if mapping.same(&columns[i], have, &cells[from]) => have.clone(),
                        _ => cells[from].clone(),
                    })
                    .collect();
                (key.clone(), cells)
            })
            .collect();
        Plan::draft(columns, &self.inputs.key, &current, &desired).map_err(refuse)
    }

    /// Checks a fresh export of the target against the plan's expectations.
    pub fn preflight(&self, format: Format, text: String) -> Result<String, Refused> {
        let mapping = Mapping::parse(&self.inputs.mapping).map_err(refuse)?;
        let raw = read("Fresh", &Source { format, text })?;
        let fresh = mapping.apply(&raw).map_err(refuse)?;
        let columns = self.target_columns(&self.session.base().columns);
        if let Some(missing) = columns.iter().find(|c| fresh.col(c).is_none()) {
            return Err(Refused(format!("the fresh export has no {missing} column")));
        }
        let plan = self.plan()?;
        let (drift, _) = plan.preflight(&rows(&fresh, &self.inputs.key, &columns)?);
        let steps = plan.steps().len();
        Ok(match drift.first() {
            None => format!("Preflight clean: the target matches what was reviewed; {steps} planned changes apply."),
            Some(d) => format!(
                "The target has drifted: {} differences since the review. First: {} {} was {}, now {}.",
                drift.len(),
                d.key,
                d.column.as_deref().unwrap_or("record"),
                d.expected,
                d.found
            ),
        })
    }
}
