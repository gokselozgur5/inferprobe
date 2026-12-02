//! CLI argument parser for tail-latency subcommand.

/// Parsed arguments for `inferprobe tail-latency`.
#[derive(Debug, Clone, PartialEq)]
pub struct TailLatencyArgs {
    pub trace_file: String,
    pub limit: usize,
    pub json: bool,
}

/// Parses `inferprobe tail-latency <trace.json> [--limit N] [--json]`.
pub fn parse_tail_latency(args: &[String]) -> Result<TailLatencyArgs, String> {
    let (trace_file, limit, json) = super::parse_trace_limit_args(args, "tail-latency")?;
    Ok(TailLatencyArgs {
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
    fn test_parse_tail_latency_valid_defaults_and_dispatch() {
        let def = parse_tail_latency(&s(&["trace.json"])).expect("defaults");
        assert_eq!(
            def,
            TailLatencyArgs {
                trace_file: "trace.json".into(),
                limit: 10,
                json: false
            }
        );
        let cmd = parse_cli_args(&s(&[
            "inferprobe",
            "tail-latency",
            "--json",
            "--limit",
            "5",
            "t.json",
        ]))
        .expect("dispatches tail-latency");
        assert_eq!(
            cmd,
            CliCommand::TailLatency(TailLatencyArgs {
                trace_file: "t.json".into(),
                limit: 5,
                json: true
            })
        );
    }

    #[test]
    fn test_parse_tail_latency_rejects_invalid_flags_and_inputs() {
        for bad in [
            &[][..],
            &["--json"],
            &["t.json", "--limit"],
            &["t.json", "--limit", "0"],
            &["t.json", "--limit", "-1"],
            &["t.json", "--limit", "abc"],
            &["t.json", "--limit", "2", "--limit", "3"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(
                parse_tail_latency(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
