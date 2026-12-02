//! CLI argument parser for concurrency-peak subcommand.

/// Parsed arguments for `inferprobe concurrency-peak`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcurrencyPeakArgs {
    pub trace_file: String,
    pub max_concurrent: Option<usize>,
    pub json: bool,
}

/// Parses `inferprobe concurrency-peak <trace.json> [--max-concurrent N] [--json]`.
pub fn parse_concurrency_peak(args: &[String]) -> Result<ConcurrencyPeakArgs, String> {
    let (mut trace_file, mut max_concurrent, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-concurrent" if max_concurrent.is_some() => {
                return Err("duplicate flag '--max-concurrent'".into());
            }
            "--max-concurrent" => {
                max_concurrent = Some(super::parse_pos_usize(args, &mut i, "--max-concurrent")?);
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown concurrency-peak flag '{other}'"));
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected concurrency-peak argument '{path}'"));
            }
            path => (trace_file, i) = (Some(path.to_string()), i + 1),
        }
    }
    Ok(ConcurrencyPeakArgs {
        trace_file: trace_file.ok_or("concurrency-peak requires <trace.json>")?,
        max_concurrent,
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
    fn test_parse_concurrency_peak_valid_flags_and_dispatch() {
        let min = parse_concurrency_peak(&s(&["t.json"])).unwrap();
        assert_eq!(
            min,
            ConcurrencyPeakArgs {
                trace_file: "t.json".into(),
                max_concurrent: None,
                json: false
            }
        );

        let full = parse_cli_args(&s(&[
            "inferprobe",
            "concurrency-peak",
            "--json",
            "--max-concurrent",
            "4",
            "t.json",
        ]))
        .unwrap();
        assert_eq!(
            full,
            CliCommand::ConcurrencyPeak(ConcurrencyPeakArgs {
                trace_file: "t.json".into(),
                max_concurrent: Some(4),
                json: true
            })
        );
    }

    #[test]
    fn test_parse_concurrency_peak_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["--json"],
            &["--max-concurrent", "4"],
            &["t.json", "--max-concurrent"],
            &["t.json", "--max-concurrent", "0"],
            &["t.json", "--max-concurrent", "abc"],
            &["t.json", "--max-concurrent", "-1"],
            &["t.json", "--max-concurrent", "1", "--max-concurrent", "2"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(
                parse_concurrency_peak(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
