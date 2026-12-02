//! CLI argument parser for top subcommand.

/// Parsed arguments for `inferprobe top`.
#[derive(Debug, Clone, PartialEq)]
pub struct TopArgs {
    pub trace_file: String,
    pub limit: usize,
    pub json: bool,
}

fn parse_limit(args: &[String], i: &mut usize) -> Result<usize, String> {
    let raw = args.get(*i + 1).ok_or("--limit requires a value")?;
    let val: usize = raw
        .parse()
        .map_err(|_| format!("invalid --limit value '{raw}'"))?;
    if val == 0 {
        return Err("--limit must be >= 1, got 0".into());
    }
    *i += 2;
    Ok(val)
}

/// Parses `inferprobe top <trace.json> [--limit N] [--json]`.
pub fn parse_top(args: &[String]) -> Result<TopArgs, String> {
    let (mut trace_file, mut limit, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--limit" if limit.is_some() => return Err("duplicate flag '--limit'".into()),
            "--limit" => limit = Some(parse_limit(args, &mut i)?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => return Err(format!("unknown top flag '{other}'")),
            path if trace_file.is_some() => {
                return Err(format!("unexpected top argument '{path}'"))
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("top requires <trace.json>")?;
    Ok(TopArgs {
        trace_file,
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
