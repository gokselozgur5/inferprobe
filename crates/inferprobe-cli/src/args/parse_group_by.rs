//! CLI argument parser for group-by subcommand.

use inferprobe_core::GroupSortBy;

/// Parsed arguments for `inferprobe group-by`.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupByArgs {
    pub trace_file: String,
    pub sort_by: GroupSortBy,
    pub limit: usize,
    pub json: bool,
}

fn parse_sort_flag(args: &[String], i: &mut usize) -> Result<GroupSortBy, String> {
    let raw = args.get(*i + 1).ok_or("--sort-by requires a value")?;
    let val = GroupSortBy::parse(raw)?;
    *i += 2;
    Ok(val)
}

/// Parses `inferprobe group-by <trace.json> [--sort-by total|count|avg|max] [--limit N] [--json]`.
pub fn parse_group_by(args: &[String]) -> Result<GroupByArgs, String> {
    let (mut trace_file, mut sort_by, mut limit, mut json, mut i) = (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--sort-by" if sort_by.is_some() => return Err("duplicate flag '--sort-by'".into()),
            "--sort-by" => sort_by = Some(parse_sort_flag(args, &mut i)?),
            "--limit" if limit.is_some() => return Err("duplicate flag '--limit'".into()),
            "--limit" => limit = Some(super::parse_limit(args, &mut i)?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown group-by flag '{other}'"));
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected group-by argument '{path}'"));
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("group-by requires <trace.json>")?;
    Ok(GroupByArgs {
        trace_file,
        sort_by: sort_by.unwrap_or(GroupSortBy::Total),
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
    fn test_parse_group_by_valid_defaults_and_dispatch() {
        let def = parse_group_by(&s(&["trace.json"])).expect("defaults");
        assert_eq!(
            def,
            GroupByArgs {
                trace_file: "trace.json".into(),
                sort_by: GroupSortBy::Total,
                limit: 10,
                json: false,
            }
        );
        for (raw, expected) in [
            ("total", GroupSortBy::Total),
            ("count", GroupSortBy::Count),
            ("avg", GroupSortBy::Avg),
            ("max", GroupSortBy::Max),
        ] {
            let cmd = parse_cli_args(&s(&[
                "inferprobe",
                "group-by",
                "--json",
                "--sort-by",
                raw,
                "--limit",
                "4",
                "t.json",
            ]))
            .expect("dispatches group-by");
            assert_eq!(
                cmd,
                CliCommand::GroupBy(GroupByArgs {
                    trace_file: "t.json".into(),
                    sort_by: expected,
                    limit: 4,
                    json: true,
                })
            );
        }
    }

    #[test]
    fn test_parse_group_by_rejects_invalid_flags_and_inputs() {
        for bad in [
            &[][..],
            &["--json"],
            &["t.json", "--sort-by"],
            &["t.json", "--sort-by", "p99"],
            &["t.json", "--sort-by", "avg", "--sort-by", "max"],
            &["t.json", "--limit"],
            &["t.json", "--limit", "0"],
            &["t.json", "--limit", "-1"],
            &["t.json", "--limit", "abc"],
            &["t.json", "--limit", "2", "--limit", "3"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_group_by(&s(bad)).is_err(), "expected err for {bad:?}");
        }
    }
}
