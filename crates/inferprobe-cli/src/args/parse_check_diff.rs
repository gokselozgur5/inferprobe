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
