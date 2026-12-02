//! CLI argument parser for top subcommand.

/// Parsed arguments for `inferprobe top`.
#[derive(Debug, Clone, PartialEq)]
pub struct TopArgs {
    pub trace_file: String,
    pub limit: usize,
    pub json: bool,
}

/// Parses `inferprobe top <trace.json> [--limit N] [--json]`.
pub fn parse_top(args: &[String]) -> Result<TopArgs, String> {
    let (trace_file, limit, json) = super::parse_trace_limit_args(args, "top")?;
    Ok(TopArgs {
        trace_file,
        limit,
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
    fn test_parse_top_valid_defaults_and_flags() {
        let def = parse_top(&s(&["trace.json"])).expect("default limit");
        assert_eq!(
            def,
            TopArgs {
                trace_file: "trace.json".into(),
                limit: 10,
                json: false
            }
        );
        let full = parse_cli_args(&s(&[
            "inferprobe",
            "top",
            "--json",
            "--limit",
            "5",
            "t.json",
        ]))
        .expect("dispatches top");
        assert_eq!(
            full,
            CliCommand::Top(TopArgs {
                trace_file: "t.json".into(),
                limit: 5,
                json: true
            })
        );
    }

    #[test]
    fn test_parse_top_rejects_invalid_flags_and_limits() {
        for bad in [
            &[][..],
            &["--json"],
            &["t.json", "--limit"],
            &["t.json", "--limit", "0"],
            &["t.json", "--limit", "-2"],
            &["t.json", "--limit", "abc"],
            &["t.json", "--limit", "2", "--limit", "3"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_top(&s(bad)).is_err(), "expected err for {bad:?}");
        }
    }
}
