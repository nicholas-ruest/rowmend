//! Exports, reverse patches and signed receipts. Merged data is locked until checks settle.

use crate::{refuse, Refused, Workspace};
use rm_merge::Side;
use rm_value::Table;

impl Workspace {
    /// `csv`, `json`, `ion`, `reverse-left`, `reverse-right` or `journal`.
    pub fn export(&self, kind: &str) -> Result<String, Refused> {
        if kind == "journal" {
            let entries = self.entries();
            let receipts = rm_notary::receipts(&entries).map_err(refuse)?;
            let doc =
                serde_json::json!({ "root": rm_notary::root(&entries), "receipts": receipts });
            return serde_json::to_string_pretty(&doc).map_err(refuse);
        }
        if kind == "signoff" {
            let doc = serde_json::json!({
                "state": self.state_digest(),
                "history": self.signoff.events(),
            });
            return serde_json::to_string_pretty(&doc).map_err(refuse);
        }
        let open = self.probe().cells.len();
        if open > 0 {
            return Err(Refused(format!(
                "{open} conflicts can still change a check; decide them before exporting"
            )));
        }
        let output = rm_patch::materialize(&self.session.current(), Side::Right);
        let source = |t: &Table| -> rm_patch::SourceRows {
            let k = t.col(&self.inputs.key).unwrap_or(0);
            let mut rows: rm_patch::SourceRows = t
                .rows
                .iter()
                .map(|r| {
                    let cells = output
                        .columns
                        .iter()
                        .map(|c| t.col(c).map_or(rm_value::Value::Null, |i| r[i].clone()));
                    (r[k].render(), cells.collect())
                })
                .collect();
            rows.sort_by(|a, b| a.0.cmp(&b.0));
            rows
        };
        let reverse = |t: &Table| -> Result<String, Refused> {
            let rows = source(t);
            let steps = rm_patch::inverse(&output, &rows);
            if rm_patch::undo(&output, &steps) != rows {
                return Err(Refused("reverse patch failed its round-trip check".into()));
            }
            serde_json::to_string_pretty(
                &serde_json::json!({ "steps": steps, "defaulted": output.defaulted }),
            )
            .map_err(refuse)
        };
        match kind {
            "plan" => Ok(self.plan()?.json()),
            "plan-sql" => Ok(self.plan()?.sql("target_table")),
            "csv" => Ok(rm_export::csv(&output)),
            "json" => Ok(rm_export::json(&output)),
            "ion" => rm_export::ion(&output).map_err(refuse),
            "reverse-left" => reverse(&self.left),
            "reverse-right" => reverse(&self.right),
            _ => Err(Refused("unknown export".into())),
        }
    }

    /// Signs a receipt over every file of the finished cutover.
    pub fn receipt(&self, seed: &[u8; 32]) -> Result<String, Refused> {
        let inputs = serde_json::to_string(&self.inputs).map_err(refuse)?;
        let mut files = vec![(
            "rowmend-inputs.json",
            "exports, mapping and checks as reviewed",
            inputs,
        )];
        for (kind, name, role) in [
            ("csv", "rowmend-merged.csv", "merged data"),
            ("json", "rowmend-merged.json", "merged data"),
            ("ion", "rowmend-merged.ion", "merged data"),
            (
                "reverse-left",
                "rowmend-reverse-legacy.json",
                "way back to the legacy export",
            ),
            (
                "reverse-right",
                "rowmend-reverse-new.json",
                "way back to the new export",
            ),
            (
                "journal",
                "rowmend-journal.json",
                "decision journal with inclusion proofs",
            ),
            (
                "plan",
                "rowmend-plan.json",
                "change plan for the new platform, with rollback",
            ),
            ("plan-sql", "rowmend-plan.sql", "the same plan as SQL"),
            (
                "signoff",
                "rowmend-signoff.json",
                "who submitted and approved",
            ),
        ] {
            files.push((name, role, self.export(kind)?));
        }
        let artifacts: Vec<rm_attest::Artifact> = files
            .iter()
            .map(|f| rm_attest::Artifact {
                name: f.0,
                role: f.1,
                bytes: f.2.as_bytes(),
            })
            .collect();
        rm_attest::sign(seed, &artifacts).map_err(refuse)
    }

    /// Verifies a downloaded file against a receipt, independent of the open workspace.
    pub fn verify_receipt(receipt: &str, file: &[u8]) -> Result<String, Refused> {
        let (name, key) = rm_attest::identify(receipt, file).map_err(refuse)?;
        let mut verdict = format!(
            "{name} matches the signed receipt. Signer key {}",
            &key[..16]
        );
        if name == "rowmend-journal.json" {
            let text = std::str::from_utf8(file).map_err(refuse)?;
            let n = rm_notary::verify_journal(text).map_err(refuse)?;
            verdict += &format!(". {n} journal entries proven included under its root");
        }
        Ok(verdict)
    }
}
