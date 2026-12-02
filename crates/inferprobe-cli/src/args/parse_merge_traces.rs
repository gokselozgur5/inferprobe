//! CLI argument parser for merge-traces subcommand.

/// Parsed arguments for `inferprobe merge-traces`.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeTracesArgs {
    pub input_files: Vec<String>,
    pub out_file: Option<String>,
    pub json: bool,
}

/// Parses `inferprobe merge-traces <input1.json> <input2.json> [more...] [--out <path>] [--json]`.
pub fn parse_merge_traces(args: &[String]) -> Result<MergeTracesArgs, String> {
    let (mut input_files, mut out_file, mut json, mut i) = (Vec::new(), None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--out" if out_file.is_some() => return Err("duplicate flag '--out'".into()),
            "--out" => {
                let path = args.get(i + 1).ok_or("--out requires a file path")?;
                if path.is_empty() || path.starts_with('-') {
                    return Err(format!("invalid --out path '{path}'"));
                }
                out_file = Some(path.clone());
                i += 2;
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown merge-traces flag '{other}'"))
            }
            path => {
                input_files.push(path.to_string());
                i += 1;
            }
        }
    }
    if input_files.len() < 2 {
        return Err("merge-traces requires at least 2 input trace files".into());
    }
    Ok(MergeTracesArgs {
        input_files,
        out_file,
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
    fn test_parse_merge_traces_valid_inputs_and_flags() {
        let basic = parse_merge_traces(&s(&["a.json", "b.json"])).unwrap();
        assert_eq!(basic.input_files, s(&["a.json", "b.json"]));
        assert!(basic.out_file.is_none() && !basic.json);

        let full = parse_cli_args(&s(&[
            "inferprobe",
            "merge-traces",
            "--json",
            "a.json",
            "--out",
            "merged.json",
            "b.json",
            "c.ndjson",
        ]))
        .unwrap();
        assert_eq!(
            full,
            CliCommand::MergeTraces(MergeTracesArgs {
                input_files: s(&["a.json", "b.json", "c.ndjson"]),
                out_file: Some("merged.json".into()),
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_merge_traces_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["a.json"],
            &["a.json", "--out", "m.json"],
            &["a.json", "b.json", "--out"],
            &["a.json", "b.json", "--out", "--json"],
            &["a.json", "b.json", "--out", "x", "--out", "y"],
            &["a.json", "b.json", "--json", "--json"],
            &["a.json", "b.json", "--bogus"],
        ] {
            assert!(
                parse_merge_traces(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
