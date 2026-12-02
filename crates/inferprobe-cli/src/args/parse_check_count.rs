//! CLI argument parser for check-count subcommand.

/// Parsed arguments for `inferprobe check-count`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckCountArgs {
    pub trace_file: String,
    pub min_count: Option<usize>,
    pub max_count: Option<usize>,
    pub json: bool,
}

/// Parses `inferprobe check-count <trace.json> [--min N] [--max M] [--json]`.
pub fn parse_check_count(args: &[String]) -> Result<CheckCountArgs, String> {
    let (mut min_count, mut max_count) = (None, None);
    let (trace_file, json) =
        super::parse_trace_flag_args(args, "check-count", |a, i| match a[*i].as_str() {
            "--min" => super::set_pos_usize(&mut min_count, a, i, "--min").map(|()| true),
            "--max" => super::set_pos_usize(&mut max_count, a, i, "--max").map(|()| true),
            _ => Ok(false),
        })?;
    if min_count.is_none() && max_count.is_none() {
        return Err("check-count requires --min or --max".into());
    }
    if let Some((min, max)) = min_count.zip(max_count).filter(|(a, b)| a > b) {
        return Err(format!("--min ({min}) must be <= --max ({max})"));
    }
    Ok(CheckCountArgs {
        trace_file,
        min_count,
        max_count,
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
    fn test_parse_check_count_valid_flags_and_dispatch() {
        let min_only = parse_check_count(&s(&["t.json", "--min", "2"])).unwrap();
        assert_eq!((min_only.min_count, min_only.max_count), (Some(2), None));
        assert!(!min_only.json);

        let max_only = parse_check_count(&s(&["--max", "5", "t.json"])).unwrap();
        assert_eq!((max_only.min_count, max_only.max_count), (None, Some(5)));

        let cmd = parse_cli_args(&s(&[
            "inferprobe",
            "check-count",
            "--json",
            "--max",
            "8",
            "t.json",
            "--min",
            "3",
        ]))
        .unwrap();
        assert_eq!(
            cmd,
            CliCommand::CheckCount(CheckCountArgs {
                trace_file: "t.json".into(),
                min_count: Some(3),
                max_count: Some(8),
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_check_count_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["t.json"],
            &["t.json", "--json"],
            &["--min", "1"],
            &["t.json", "--min"],
            &["t.json", "--max"],
            &["t.json", "--min", "0"],
            &["t.json", "--max", "0"],
            &["t.json", "--min", "-1"],
            &["t.json", "--max", "1.5"],
            &["t.json", "--min", "abc"],
            &["t.json", "--min", "5", "--max", "2"],
            &["t.json", "--min", "1", "--min", "2"],
            &["t.json", "--max", "1", "--max", "2"],
            &["t.json", "--min", "1", "--json", "--json"],
            &["t.json", "--min", "1", "--bogus"],
            &["a.json", "b.json", "--min", "1"],
        ] {
            assert!(
                parse_check_count(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
