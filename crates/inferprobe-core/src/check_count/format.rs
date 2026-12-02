//! JSON and human-readable text formatters for span-count gate reports.

use super::CheckCountReport;

fn fmt_opt(val: Option<usize>, none: &str) -> String {
    val.map_or_else(|| none.into(), |v| v.to_string())
}

impl CheckCountReport {
    /// Serializes the span-count gate report into a single-line JSON string.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"passed\":{},\"span_count\":{},\"min_count\":{},\"max_count\":{}}}",
            self.passed,
            self.span_count,
            fmt_opt(self.min_count, "null"),
            fmt_opt(self.max_count, "null"),
        )
    }

    /// Formats the span-count gate summary and pass/fail status as text.
    pub fn to_text(&self) -> String {
        let status = if self.passed { "PASSED" } else { "FAILED" };
        let detail = match (self.min_count, self.max_count) {
            (Some(min), _) if self.span_count < min => {
                format!("span_count={} < min={min}", self.span_count)
            }
            (_, Some(max)) if self.span_count > max => {
                format!("span_count={} > max={max}", self.span_count)
            }
            (Some(min), Some(max)) => {
                format!("min={min} <= span_count={} <= max={max}", self.span_count)
            }
            (Some(min), None) => format!("span_count={} >= min={min}", self.span_count),
            (None, Some(max)) => format!("span_count={} <= max={max}", self.span_count),
            (None, None) => format!("span_count={}", self.span_count),
        };
        format!(
            "inferprobe check-count (spans={}, min={}, max={})\nSTATUS: {status} ({detail})\n",
            self.span_count,
            fmt_opt(self.min_count, "none"),
            fmt_opt(self.max_count, "none"),
        )
    }
}
