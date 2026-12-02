//! CLI argument parser for check-names subcommand.

/// Parsed arguments for `inferprobe check-names`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckNamesArgs {
    pub trace_file: String,
    pub patterns: Vec<String>,
    pub json: bool,
}

/// Parses `inferprobe check-names <trace.json> --forbid <pattern> [--forbid <pattern>...] [--json]`.
pub fn parse_check_names(args: &[String]) -> Result<CheckNamesArgs, String> {
    let (mut trace_file, mut patterns, mut json, mut i) = (None, Vec::new(), false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--forbid" => {
                let pat = args.get(i + 1).ok_or("--forbid requires a pattern")?;
                if pat.trim().is_empty() {
                    return Err("--forbid pattern must not be empty or whitespace-only".into());
                }
                patterns.push(pat.clone());
                i += 2;
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown check-names flag '{other}'"));
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected check-names argument '{path}'"));
            }
            path => (trace_file, i) = (Some(path.to_string()), i + 1),
        }
    }
    if patterns.is_empty() {
        return Err("check-names requires at least one --forbid <pattern>".into());
    }
    Ok(CheckNamesArgs {
        trace_file: trace_file.ok_or("check-names requires <trace.json>")?,
        patterns,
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
    fn test_parse_check_names_valid_flags_and_dispatch() {
        assert_eq!(
            parse_check_names(&s(&["t.json", "--forbid", "debug"])).unwrap(),
            CheckNamesArgs {
                trace_file: "t.json".into(),
                patterns: vec!["debug".into()],
                json: false,
            }
        );
        assert_eq!(
            parse_cli_args(&s(&[
                "inferprobe",
                "check-names",
                "--json",
                "--forbid",
                "debug",
                "t.json",
                "--forbid",
                "fallback",
            ]))
            .unwrap(),
            CliCommand::CheckNames(CheckNamesArgs {
                trace_file: "t.json".into(),
                patterns: vec!["debug".into(), "fallback".into()],
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_check_names_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["t.json"],
            &["t.json", "--json"],
            &["--forbid", "debug"],
            &["t.json", "--forbid"],
            &["t.json", "--forbid", ""],
            &["t.json", "--forbid", "   \t "],
            &["t.json", "--forbid", "debug", "--json", "--json"],
            &["t.json", "--forbid", "debug", "--bogus"],
            &["a.json", "b.json", "--forbid", "debug"],
        ] {
            assert!(
                parse_check_names(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
