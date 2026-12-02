//! CLI argument parser for sort-trace subcommand.

/// Parsed arguments for `inferprobe sort-trace`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SortTraceArgs {
    pub trace_file: String,
    pub out_file: Option<String>,
    pub json: bool,
}

/// Parses `inferprobe sort-trace <trace.json> [--out <path>] [--json]`.
pub fn parse_sort_trace(args: &[String]) -> Result<SortTraceArgs, String> {
    let (trace_file, out_file, json) = super::parse_trace_out_impl(args, "sort-trace", true)?;
    Ok(SortTraceArgs {
        trace_file,
        out_file,
        json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{parse_cli_args, CliCommand};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_sort_trace_valid_and_dispatch() {
        let def = parse_sort_trace(&s(&["trace.json"])).expect("defaults");
        assert_eq!(
            def,
            SortTraceArgs {
                trace_file: "trace.json".into(),
                out_file: None,
                json: false,
            }
        );
        let full = parse_cli_args(&s(&[
            "inferprobe",
            "sort-trace",
            "--json",
            "--out",
            "sorted.json",
            "t.json",
        ]))
        .expect("dispatches sort-trace");
        assert_eq!(
            full,
            CliCommand::SortTrace(SortTraceArgs {
                trace_file: "t.json".into(),
                out_file: Some("sorted.json".into()),
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_sort_trace_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["--json"],
            &["--out", "s.json"],
            &["t.json", "--out"],
            &["t.json", "--out", ""],
            &["t.json", "--out", "--json"],
            &["t.json", "--out", "a", "--out", "b"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_sort_trace(&s(bad)).is_err(), "expected err: {bad:?}");
        }
    }
}
