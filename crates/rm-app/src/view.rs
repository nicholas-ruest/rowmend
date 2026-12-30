//! Presentation model. All state words are decided here, never in the browser.

use serde::Serialize;

/// One export's candidate for a field.
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct Choice {
    /// Position in the candidate domain.
    pub index: usize,
    /// Rendered value.
    pub value: String,
    /// `left`, `right`, `base`.
    pub sides: Vec<String>,
}

/// One row of the paired diff.
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct FieldView {
    /// Column, or `null` for row existence.
    pub column: Option<String>,
    /// Human label.
    pub label: String,
    /// Legacy value (`null` when the export lacks it).
    pub left: Option<String>,
    /// New value.
    pub right: Option<String>,
    /// Snapshot value.
    pub base: Option<String>,
    /// Merged value when determined.
    pub merged: Option<String>,
    /// `same`, `auto`, `needed`, `optional` or `decided`.
    pub state: String,
    /// Indexes of checks this conflict can change.
    pub checks: Vec<usize>,
    /// Candidates for a conflict.
    pub choices: Vec<Choice>,
    /// Chosen candidate index.
    pub chosen: Option<usize>,
    /// `reviewer` or `rules`.
    pub actor: Option<String>,
}

/// One record with every field.
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct RecordView {
    /// Row key.
    pub key: String,
    /// Display name.
    pub title: String,
    /// Fields, existence first when it is in question.
    pub fields: Vec<FieldView>,
}

/// One cutover check.
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct CheckView {
    /// Source text.
    pub text: String,
    /// True when only one answer is possible.
    pub settled: bool,
    /// Conflicts that can still change it.
    pub needed: usize,
    /// Answer rows when settled.
    pub answer: Vec<(String, String)>,
}

/// One journal line.
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct JournalView {
    /// Position.
    pub index: usize,
    /// Description.
    pub text: String,
    /// Witness link.
    pub link: String,
}

/// A systematic difference that can be settled at once.
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct PatternView {
    /// Identifier for the accept command.
    pub id: usize,
    /// Human column label.
    pub label: String,
    /// Relation in words.
    pub relation: String,
    /// Records it covers.
    pub records: usize,
    /// Of those, still undecided.
    pub undecided: usize,
    /// One member as `legacy → new`.
    pub example: String,
}

/// Sign-off standing.
#[derive(Clone, Debug, Default, Serialize, ts_rs::TS)]
pub struct SignoffView {
    /// `locked`, `open`, `submitted`, `approved` or `stale`.
    pub state: String,
    /// One sentence.
    pub detail: String,
}

/// Everything the editor draws.
#[derive(Clone, Debug, Serialize, ts_rs::TS)]
pub struct View {
    /// Differing records, needed first.
    pub navigator: Vec<rm_review::NavItem>,
    /// Details keyed like the navigator.
    pub records: Vec<RecordView>,
    /// Checks.
    pub checks: Vec<CheckView>,
    /// Conflicting cells in total.
    pub conflicts: usize,
    /// Still needed.
    pub needed: usize,
    /// Decided.
    pub decided: usize,
    /// Records with no difference at all.
    pub identical: usize,
    /// Next record and column the triage order suggests.
    pub next: Option<(String, Option<String>)>,
    /// Journal, oldest first.
    pub journal: Vec<JournalView>,
    /// Merkle root of the journal.
    pub root: String,
    /// What ingestion, alignment, identity and merge did, in words.
    pub report: Vec<String>,
    /// Systematic differences.
    pub patterns: Vec<PatternView>,
    /// Approval standing.
    pub signoff: SignoffView,
    /// Domain events of this session, in words.
    pub activity: Vec<String>,
}
