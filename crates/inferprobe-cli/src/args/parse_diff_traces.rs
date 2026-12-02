//! CLI argument parser for diff-traces subcommand.

/// Parsed arguments for `inferprobe diff-traces`.
#[derive(Debug, Clone, PartialEq)]
pub struct DiffTracesArgs {
    pub baseline_file: String,
    pub candidate_file: String,
    pub limit: usize,
    pub json: bool,
}

/// Parses `inferprobe diff-traces <baseline.json> <candidate.json> [--limit N] [--json]`.
pub fn parse_diff_traces(args: &[String]) -> Result<DiffTracesArgs, String> {
    let (mut files, mut limit, mut json, mut i) = (Vec::new(), None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--limit" if limit.is_some() => return Err("duplicate flag '--limit'".into()),
            "--limit" => limit = Some(super::parse_limit(args, &mut i)?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown diff-traces flag '{other}'"))
            }
            path => {
                files.push(path.to_string());
                i += 1;
            }
        }
    }
    if files.len() < 2 {
        return Err("diff-traces requires <baseline.json> <candidate.json>".into());
    }
    if files.len() > 2 {
        return Err(format!("unexpected diff-traces argument '{}'", files[2]));
    }
    Ok(DiffTracesArgs {
        baseline_file: files.remove(0),
        candidate_file: files.remove(0),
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
    fn test_parse_diff_traces_defaults_and_flags() {
        let def = parse_diff_traces(&s(&["a.json", "b.json"])).expect("default limit");
        assert_eq!(
            def,
            DiffTracesArgs {
                baseline_file: "a.json".into(),
                candidate_file: "b.json".into(),
                limit: 10,
                json: false,
            }
        );
        let full = parse_cli_args(&s(&[
            "inferprobe",
            "diff-traces",
            "--json",
            "a.json",
            "--limit",
            "5",
            "b.json",
        ]))
        .expect("dispatches diff-traces");
        assert_eq!(
            full,
            CliCommand::DiffTraces(DiffTracesArgs {
                baseline_file: "a.json".into(),
                candidate_file: "b.json".into(),
                limit: 5,
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_diff_traces_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["a.json"],
            &["a.json", "b.json", "c.json"],
            &["a.json", "b.json", "--limit"],
            &["a.json", "b.json", "--limit", "0"],
            &["a.json", "b.json", "--limit", "-2"],
            &["a.json", "b.json", "--limit", "abc"],
            &["a.json", "b.json", "--limit", "2", "--limit", "3"],
            &["a.json", "b.json", "--json", "--json"],
            &["a.json", "b.json", "--bogus"],
        ] {
            assert!(
                parse_diff_traces(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
