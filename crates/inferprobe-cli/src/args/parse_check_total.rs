//! CLI argument parser for check-total subcommand.

/// Parsed arguments for `inferprobe check-total`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckTotalArgs {
    pub trace_file: String,
    pub max_total_ms: f64,
    pub json: bool,
}

/// Parses `inferprobe check-total <trace.json> --max-total-ms X [--json]`.
pub fn parse_check_total(args: &[String]) -> Result<CheckTotalArgs, String> {
    let (trace_file, max_total_ms, json) =
        super::parse_trace_nonneg_args(args, "check-total", "--max-total-ms")?;
    Ok(CheckTotalArgs {
        trace_file,
        max_total_ms,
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
    fn test_parse_check_total_flags_and_dispatch() {
        let basic = parse_check_total(&s(&["trace.json", "--max-total-ms", "0"])).unwrap();
        assert_eq!(
            basic,
            CheckTotalArgs {
                trace_file: "trace.json".into(),
                max_total_ms: 0.0,
                json: false,
            }
        );
        let cmd = parse_cli_args(&s(&[
            "inferprobe",
            "check-total",
            "--json",
            "--max-total-ms",
            "12.5",
            "t.json",
        ]))
        .unwrap();
        assert_eq!(
            cmd,
            CliCommand::CheckTotal(CheckTotalArgs {
                trace_file: "t.json".into(),
                max_total_ms: 12.5,
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_check_total_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["t.json"],
            &["--max-total-ms", "1.0"],
            &["t.json", "--max-total-ms"],
            &["t.json", "--max-total-ms", "-0.1"],
            &["t.json", "--max-total-ms", "NaN"],
            &["t.json", "--max-total-ms", "inf"],
            &["t.json", "--max-total-ms", "abc"],
            &["t.json", "--max-total-ms", "1", "--max-total-ms", "2"],
            &["t.json", "--max-total-ms", "1", "--json", "--json"],
            &["t.json", "--max-total-ms", "1", "--bogus"],
            &["a.json", "b.json", "--max-total-ms", "1"],
        ] {
            assert!(
                parse_check_total(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
