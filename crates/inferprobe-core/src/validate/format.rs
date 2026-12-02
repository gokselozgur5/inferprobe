//! JSON and human-readable text formatters for trace validation reports.

use super::ValidateReport;
use crate::trace::escape_json;

impl ValidateReport {
    /// Serializes the validation report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        let error_json = self
            .error
            .as_deref()
            .map_or_else(|| "null".into(), |msg| format!("\"{}\"", escape_json(msg)));
        format!(
            "{{\"valid\":{},\"span_count\":{},\"unique_names\":{},\"error\":{}}}",
            self.valid, self.span_count, self.unique_names, error_json,
        )
    }
}
