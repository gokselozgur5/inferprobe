//! CLI argument parser for check-gap subcommand.

/// Parsed arguments for `inferprobe check-gap`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckGapArgs {
    pub trace_file: String,
    pub max_gap_ms: f64,
    pub json: bool,
}

/// Parses `inferprobe check-gap <trace.json> --max-gap-ms X [--json]`.
pub fn parse_check_gap(args: &[String]) -> Result<CheckGapArgs, String> {
    let (trace_file, max_gap_ms, json) =
        super::parse_trace_nonneg_args(args, "check-gap", "--max-gap-ms")?;
    Ok(CheckGapArgs {
        trace_file,
        max_gap_ms,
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
    fn test_parse_check_gap_flags_and_dispatch() {
        let basic = parse_check_gap(&s(&["trace.json", "--max-gap-ms", "0"])).unwrap();
        assert_eq!(
            basic,
            CheckGapArgs {
                trace_file: "trace.json".into(),
                max_gap_ms: 0.0,
                json: false,
            }
        );
        let cmd = parse_cli_args(&s(&[
            "inferprobe",
            "check-gap",
            "--json",
            "--max-gap-ms",
            "2.5",
            "t.json",
        ]))
        .unwrap();
        assert_eq!(
            cmd,
            CliCommand::CheckGap(CheckGapArgs {
                trace_file: "t.json".into(),
                max_gap_ms: 2.5,
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_check_gap_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["t.json"],
            &["--max-gap-ms", "1.0"],
            &["t.json", "--max-gap-ms"],
            &["t.json", "--max-gap-ms", "-0.1"],
            &["t.json", "--max-gap-ms", "NaN"],
            &["t.json", "--max-gap-ms", "inf"],
            &["t.json", "--max-gap-ms", "abc"],
            &["t.json", "--max-gap-ms", "1", "--max-gap-ms", "2"],
            &["t.json", "--max-gap-ms", "1", "--json", "--json"],
            &["t.json", "--max-gap-ms", "1", "--bogus"],
            &["a.json", "b.json", "--max-gap-ms", "1"],
        ] {
            assert!(
                parse_check_gap(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
