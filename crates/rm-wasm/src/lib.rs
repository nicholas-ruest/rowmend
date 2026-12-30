//! Browser adapter: thin JSON transport over the Rust application service.
#![forbid(unsafe_code)]

use rm_app::{Format, Inputs, Workspace};
use wasm_bindgen::prelude::*;

fn js(e: impl std::fmt::Display) -> JsError {
    JsError::new(&e.to_string())
}

/// The one workspace a browser tab holds.
#[wasm_bindgen]
pub struct App {
    inner: Workspace,
}

#[wasm_bindgen]
impl App {
    /// Opens the synthetic sample.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<App, JsError> {
        Ok(App {
            inner: Workspace::open(Workspace::sample_inputs()).map_err(js)?,
        })
    }

    /// Replaces the workspace from new exports; on refusal the old one stays.
    pub fn open(&mut self, inputs_json: &str) -> Result<(), JsError> {
        let inputs: Inputs = serde_json::from_str(inputs_json).map_err(js)?;
        self.inner = Workspace::open(inputs).map_err(js)?;
        Ok(())
    }

    /// Current view as JSON.
    pub fn view(&self) -> Result<String, JsError> {
        serde_json::to_string(&self.inner.view()).map_err(js)
    }

    /// Decide a conflict; returns the text of checks that just settled.
    pub fn decide(
        &mut self,
        key: &str,
        column: Option<String>,
        choice: usize,
    ) -> Result<Vec<String>, JsError> {
        self.inner
            .decide(key, column.as_deref(), choice)
            .map_err(js)
    }

    /// Reopen a conflict.
    pub fn revert(&mut self, key: &str, column: Option<String>) -> Result<(), JsError> {
        self.inner.revert(key, column.as_deref()).map_err(js)
    }

    /// Reopen the latest decision; returns its row key.
    pub fn undo(&mut self) -> Result<String, JsError> {
        self.inner.undo().map(|a| a.key).map_err(js)
    }

    /// Apply Starlark rules.
    pub fn apply_rules(&mut self, source: &str) -> Result<usize, JsError> {
        self.inner.apply_rules(source).map_err(js)
    }

    /// Decide every undecided member of a systematic difference.
    pub fn accept_pattern(&mut self, id: usize, side: &str) -> Result<usize, JsError> {
        self.inner.accept_pattern(id, side).map_err(js)
    }

    /// Submit the settled state for approval.
    pub fn submit(&mut self, name: &str) -> Result<(), JsError> {
        self.inner.submit(name).map_err(js)
    }

    /// Approve as a second person.
    pub fn approve(&mut self, name: &str) -> Result<(), JsError> {
        self.inner.approve(name).map_err(js)
    }

    /// Check a fresh target export against the change plan.
    pub fn preflight(&self, format: &str, text: String) -> Result<String, JsError> {
        let format: Format =
            serde_json::from_value(serde_json::Value::String(format.to_owned())).map_err(js)?;
        self.inner.preflight(format, text).map_err(js)
    }

    /// Lint a rule file without running it; JSON diagnostics.
    pub fn lint_rules(source: &str) -> Result<String, JsError> {
        serde_json::to_string(&Workspace::lint_rules(source)).map_err(js)
    }

    /// Export text.
    pub fn export(&self, kind: &str) -> Result<String, JsError> {
        self.inner.export(kind).map_err(js)
    }

    /// A fresh signing seed, hex encoded, from the browser's secure random source.
    pub fn new_seed() -> Result<String, JsError> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(js)?;
        Ok(seed.iter().map(|b| format!("{b:02x}")).collect())
    }

    /// Signed receipt over every export.
    pub fn receipt(&self, seed_hex: &str) -> Result<String, JsError> {
        let mut seed = [0u8; 32];
        if seed_hex.len() != 64 || !seed_hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(js("the signing key is unreadable"));
        }
        for (i, b) in seed.iter_mut().enumerate() {
            *b = u8::from_str_radix(&seed_hex[i * 2..i * 2 + 2], 16).map_err(js)?;
        }
        self.inner.receipt(&seed).map_err(js)
    }

    /// Verify a file against a receipt.
    pub fn verify_receipt(receipt: &str, file: &[u8]) -> Result<String, JsError> {
        Workspace::verify_receipt(receipt, file).map_err(js)
    }

    /// Durable snapshot.
    pub fn save(&self) -> Result<String, JsError> {
        self.inner.save().map_err(js)
    }

    /// Restore a snapshot; on refusal the old workspace stays.
    pub fn restore(&mut self, text: &str) -> Result<(), JsError> {
        self.inner = Workspace::restore(text).map_err(js)?;
        Ok(())
    }

    /// Sample inputs, for the import dialog.
    pub fn sample_inputs() -> Result<String, JsError> {
        serde_json::to_string(&Workspace::sample_inputs()).map_err(js)
    }

    /// Sample rule file.
    pub fn sample_rules() -> String {
        Workspace::sample_rules().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Error paths construct JavaScript values and are exercised in the browser journeys.
    #[test]
    fn adapter_round_trips_the_sample() {
        let mut app = App::new().ok().unwrap();
        assert!(app.view().ok().unwrap().contains("\"needed\""));
        assert!(App::sample_inputs().ok().unwrap().contains("account"));
        assert!(app.apply_rules(&App::sample_rules()).ok().unwrap() > 0);
        let saved = app.save().ok().unwrap();
        assert!(app.restore(&saved).is_ok());
        assert_eq!(App::new_seed().ok().unwrap().len(), 64);
    }
}
