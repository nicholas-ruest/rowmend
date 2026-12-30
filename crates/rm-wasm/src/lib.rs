//! Browser adapter: thin JSON transport over the Rust application service.
#![forbid(unsafe_code)]

use rm_app::{Inputs, Workspace};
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

    /// Decide a conflict.
    pub fn decide(
        &mut self,
        key: &str,
        column: Option<String>,
        choice: usize,
    ) -> Result<(), JsError> {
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

    /// Export text.
    pub fn export(&self, kind: &str) -> Result<String, JsError> {
        self.inner.export(kind).map_err(js)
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
