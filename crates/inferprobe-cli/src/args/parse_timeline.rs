//! CLI argument parser for timeline subcommand.

/// Parsed arguments for `inferprobe timeline`.
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineArgs {
    pub trace_file: String,
    pub json: bool,
}

/// Parses `inferprobe timeline <trace.json> [--json]`.
pub fn parse_timeline(args: &[String]) -> Result<TimelineArgs, String> {
    let (trace_file, json) = super::parse_input_json_args(args, "timeline", "<trace.json>")?;
    Ok(TimelineArgs { trace_file, json })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{parse_cli_args, CliCommand};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_timeline_valid_and_dispatch() {
        let def = parse_timeline(&s(&["trace.json"])).expect("defaults");
        assert_eq!(
            def,
            TimelineArgs {
                trace_file: "trace.json".into(),
                json: false
            }
        );
        let cmd = parse_cli_args(&s(&["inferprobe", "timeline", "--json", "t.json"]))
            .expect("dispatches timeline");
        assert_eq!(
            cmd,
            CliCommand::Timeline(TimelineArgs {
                trace_file: "t.json".into(),
                json: true
            })
        );
    }

    #[test]
    fn test_parse_timeline_rejects_invalid_flags_and_positionals() {
        for bad in [
            &[][..],
            &["--json"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_timeline(&s(bad)).is_err(), "expected err for {bad:?}");
        }
    }
}
