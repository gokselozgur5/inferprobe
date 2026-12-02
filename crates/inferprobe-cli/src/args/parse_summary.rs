//! CLI argument parser for summary subcommand.

/// Parsed arguments for `inferprobe summary`.
#[derive(Debug, Clone, PartialEq)]
pub struct SummaryArgs {
    pub trace_file: String,
    pub json: bool,
}

/// Parses `inferprobe summary <trace.json> [--json]`.
pub fn parse_summary(args: &[String]) -> Result<SummaryArgs, String> {
    let (trace_file, json) = super::parse_input_json_args(args, "summary", "<trace.json>")?;
    Ok(SummaryArgs { trace_file, json })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{parse_cli_args, CliCommand};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_summary_valid_and_dispatch() {
        let def = parse_summary(&s(&["trace.json"])).expect("defaults");
        assert_eq!(
            def,
            SummaryArgs {
                trace_file: "trace.json".into(),
                json: false
            }
        );
        let cmd = parse_cli_args(&s(&["inferprobe", "summary", "--json", "t.json"]))
            .expect("dispatches summary");
        assert_eq!(
            cmd,
            CliCommand::Summary(SummaryArgs {
                trace_file: "t.json".into(),
                json: true
            })
        );
    }

    #[test]
    fn test_parse_summary_rejects_invalid_flags_and_positionals() {
        for bad in [
            &[][..],
            &["--json"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_summary(&s(bad)).is_err(), "expected err for {bad:?}");
        }
    }
}
