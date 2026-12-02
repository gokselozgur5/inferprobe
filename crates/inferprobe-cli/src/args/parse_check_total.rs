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
}
