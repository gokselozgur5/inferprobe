//! CLI argument parser for cardinality subcommand.

/// Parsed arguments for `inferprobe cardinality`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardinalityArgs {
    pub trace_file: String,
    pub max_unique: Option<usize>,
    pub limit: usize,
    pub json: bool,
}

/// Parses `inferprobe cardinality <trace.json> [--max-unique N] [--limit M] [--json]`.
pub fn parse_cardinality(args: &[String]) -> Result<CardinalityArgs, String> {
    let (mut trace_file, mut max_unique, mut limit, mut json, mut i) = (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-unique" if max_unique.is_some() => {
                return Err("duplicate flag '--max-unique'".into());
            }
            "--max-unique" => {
                max_unique = Some(super::parse_pos_usize(args, &mut i, "--max-unique")?);
            }
            "--limit" if limit.is_some() => return Err("duplicate flag '--limit'".into()),
            "--limit" => limit = Some(super::parse_limit(args, &mut i)?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown cardinality flag '{other}'"));
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected cardinality argument '{path}'"));
            }
            path => (trace_file, i) = (Some(path.to_string()), i + 1),
        }
    }
    Ok(CardinalityArgs {
        trace_file: trace_file.ok_or("cardinality requires <trace.json>")?,
        max_unique,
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
    fn test_parse_cardinality_valid_flags_and_dispatch() {
        assert_eq!(
            parse_cardinality(&s(&["t.json"])).unwrap(),
            CardinalityArgs {
                trace_file: "t.json".into(),
                max_unique: None,
                limit: 10,
                json: false,
            }
        );
        assert_eq!(
            parse_cli_args(&s(&[
                "inferprobe",
                "cardinality",
                "--json",
                "--max-unique",
                "12",
                "--limit",
                "5",
                "t.json",
            ]))
            .unwrap(),
            CliCommand::Cardinality(CardinalityArgs {
                trace_file: "t.json".into(),
                max_unique: Some(12),
                limit: 5,
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_cardinality_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["--json"],
            &["--max-unique", "5"],
            &["--limit", "3"],
            &["t.json", "--max-unique"],
            &["t.json", "--max-unique", "0"],
            &["t.json", "--max-unique", "-1"],
            &["t.json", "--max-unique", "abc"],
            &["t.json", "--limit"],
            &["t.json", "--limit", "0"],
            &["t.json", "--limit", "-2"],
            &["t.json", "--limit", "abc"],
            &["t.json", "--max-unique", "1", "--max-unique", "2"],
            &["t.json", "--limit", "1", "--limit", "2"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(
                parse_cardinality(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
