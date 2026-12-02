//! CLI argument parser for check-trace subcommand.

/// Parsed arguments for `inferprobe check-trace`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckTraceArgs {
    pub trace_file: String,
    pub max_span_ms: Option<f64>,
    pub max_rss_mb: Option<f64>,
    pub json: bool,
}

/// Parses `inferprobe check-trace <trace.json> [--max-span-ms X] [--max-rss-mb M] [--json]`.
pub fn parse_check_trace(args: &[String]) -> Result<CheckTraceArgs, String> {
    let (mut trace_file, mut max_span_ms, mut max_rss_mb, mut json, mut i) =
        (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-span-ms" => {
                super::set_nonneg_flag(&mut max_span_ms, args, &mut i, "--max-span-ms")?
            }
            "--max-rss-mb" => {
                super::set_nonneg_flag(&mut max_rss_mb, args, &mut i, "--max-rss-mb")?
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown check-trace flag '{other}'"))
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected check-trace argument '{path}'"))
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("check-trace requires <trace.json>")?;
    if max_span_ms.is_none() && max_rss_mb.is_none() {
        return Err("check-trace requires --max-span-ms or --max-rss-mb".into());
    }
    Ok(CheckTraceArgs {
        trace_file,
        max_span_ms,
        max_rss_mb,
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
    fn test_parse_check_trace_valid_flags_and_dispatch() {
        let one = parse_check_trace(&s(&["t.json", "--max-span-ms", "5.5"])).unwrap();
        assert_eq!(one.max_span_ms, Some(5.5));
        assert!(one.max_rss_mb.is_none() && !one.json);

        let full = parse_cli_args(&s(&[
            "inferprobe",
            "check-trace",
            "--json",
            "--max-rss-mb",
            "32",
            "t.json",
            "--max-span-ms",
            "4.0",
        ]))
        .unwrap();
        assert_eq!(
            full,
            CliCommand::CheckTrace(CheckTraceArgs {
                trace_file: "t.json".into(),
                max_span_ms: Some(4.0),
                max_rss_mb: Some(32.0),
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_check_trace_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["t.json"],
            &["t.json", "--json"],
            &["--max-span-ms", "5"],
            &["t.json", "--max-span-ms"],
            &["t.json", "--max-rss-mb", "-1"],
            &["t.json", "--max-span-ms", "NaN"],
            &["t.json", "--max-span-ms", "1", "--max-span-ms", "2"],
            &["t.json", "--max-rss-mb", "1", "--max-rss-mb", "2"],
            &["t.json", "--max-span-ms", "1", "--json", "--json"],
            &["t.json", "--max-span-ms", "1", "--bogus"],
            &["a.json", "b.json", "--max-span-ms", "1"],
        ] {
            assert!(
                parse_check_trace(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
