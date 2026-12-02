//! CLI argument parser for check-diff subcommand.

/// Parsed arguments for `inferprobe check-diff`.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckDiffArgs {
    pub baseline_file: String,
    pub candidate_file: String,
    pub max_regression_pct: f64,
    pub json: bool,
}

/// Parses `inferprobe check-diff <baseline.json> <candidate.json> [--max-regression-pct P] [--json]`.
pub fn parse_check_diff(args: &[String]) -> Result<CheckDiffArgs, String> {
    let mut max_reg = None;
    let (baseline_file, candidate_file, json) =
        super::parse_two_trace_args(args, "check-diff", |a, i| match a[*i].as_str() {
            "--max-regression-pct" => {
                super::set_nonneg_flag(&mut max_reg, a, i, "--max-regression-pct")?;
                Ok(true)
            }
            _ => Ok(false),
        })?;
    Ok(CheckDiffArgs {
        baseline_file,
        candidate_file,
        max_regression_pct: max_reg.unwrap_or(10.0),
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
    fn test_parse_check_diff_defaults_and_flags() {
        let def = parse_check_diff(&s(&["a.json", "b.json"])).unwrap();
        assert_eq!(def.max_regression_pct, 10.0);
        assert!(!def.json && def.baseline_file == "a.json" && def.candidate_file == "b.json");
        let full = parse_cli_args(&s(&[
            "inferprobe",
            "check-diff",
            "--json",
            "a.json",
            "--max-regression-pct",
            "5.5",
            "b.json",
        ]))
        .unwrap();
        assert_eq!(
            full,
            CliCommand::CheckDiff(CheckDiffArgs {
                baseline_file: "a.json".into(),
                candidate_file: "b.json".into(),
                max_regression_pct: 5.5,
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_check_diff_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["a.json"],
            &["a.json", "b.json", "c.json"],
            &["a.json", "b.json", "--max-regression-pct"],
            &["a.json", "b.json", "--max-regression-pct", "-1"],
            &["a.json", "b.json", "--max-regression-pct", "NaN"],
            &[
                "a.json",
                "b.json",
                "--max-regression-pct",
                "1",
                "--max-regression-pct",
                "2",
            ],
            &["a.json", "b.json", "--json", "--json"],
            &["a.json", "b.json", "--bogus"],
        ] {
            assert!(
                parse_check_diff(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
