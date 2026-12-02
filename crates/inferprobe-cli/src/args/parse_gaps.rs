//! CLI argument parser for gaps subcommand.

/// Parsed arguments for `inferprobe gaps`.
#[derive(Debug, Clone, PartialEq)]
pub struct GapsArgs {
    pub trace_file: String,
    pub min_gap_ms: f64,
    pub limit: usize,
    pub json: bool,
}

/// Parses `inferprobe gaps <trace.json> [--min-gap-ms X] [--limit N] [--json]`.
pub fn parse_gaps(args: &[String]) -> Result<GapsArgs, String> {
    let (mut trace_file, mut min_gap_ms, mut limit, mut json, mut i) = (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--min-gap-ms" => {
                super::set_nonneg_flag(&mut min_gap_ms, args, &mut i, "--min-gap-ms")?
            }
            "--limit" if limit.is_some() => return Err("duplicate flag '--limit'".into()),
            "--limit" => limit = Some(super::parse_limit(args, &mut i)?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => return Err(format!("unknown gaps flag '{other}'")),
            path if trace_file.is_some() => {
                return Err(format!("unexpected gaps argument '{path}'"));
            }
            path => (trace_file, i) = (Some(path.to_string()), i + 1),
        }
    }
    Ok(GapsArgs {
        trace_file: trace_file.ok_or("gaps requires <trace.json>")?,
        min_gap_ms: min_gap_ms.unwrap_or(0.0),
        limit: limit.unwrap_or(10),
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
    fn test_parse_gaps_defaults_flags_and_dispatch() {
        assert_eq!(
            parse_gaps(&s(&["t.json"])).unwrap(),
            GapsArgs {
                trace_file: "t.json".into(),
                min_gap_ms: 0.0,
                limit: 10,
                json: false,
            }
        );
        assert_eq!(
            parse_cli_args(&s(&[
                "inferprobe",
                "gaps",
                "--json",
                "--min-gap-ms",
                "1.5",
                "--limit",
                "4",
                "t.json",
            ]))
            .unwrap(),
            CliCommand::Gaps(GapsArgs {
                trace_file: "t.json".into(),
                min_gap_ms: 1.5,
                limit: 4,
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_gaps_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["--json"],
            &["--min-gap-ms", "1.0"],
            &["t.json", "--min-gap-ms"],
            &["t.json", "--min-gap-ms", "-0.1"],
            &["t.json", "--min-gap-ms", "NaN"],
            &["t.json", "--min-gap-ms", "inf"],
            &["t.json", "--limit"],
            &["t.json", "--limit", "0"],
            &["t.json", "--limit", "-2"],
            &["t.json", "--limit", "abc"],
            &["t.json", "--min-gap-ms", "1", "--min-gap-ms", "2"],
            &["t.json", "--limit", "1", "--limit", "2"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_gaps(&s(bad)).is_err(), "expected err for {bad:?}");
        }
    }
}
