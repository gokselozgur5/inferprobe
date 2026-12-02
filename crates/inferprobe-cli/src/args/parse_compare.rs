//! CLI argument parser for compare subcommand.

use inferprobe_core::ComparePolicy;

/// Parsed arguments for `inferprobe compare`.
#[derive(Debug, Clone, PartialEq)]
pub struct CompareArgs {
    pub baseline_file: String,
    pub candidate_file: String,
    pub max_regression_pct: Option<f64>,
    pub max_p99_pct: Option<f64>,
    pub max_mean_pct: Option<f64>,
    pub json: bool,
}

impl CompareArgs {
    /// Builds a `ComparePolicy` with 10.0% default regression gate when no legacy threshold overrides it.
    pub fn policy(&self) -> ComparePolicy {
        let use_default_gate = self.max_regression_pct.is_some()
            || (self.max_p99_pct.is_none() && self.max_mean_pct.is_none());
        ComparePolicy {
            max_regression_pct: if use_default_gate {
                Some(self.max_regression_pct.unwrap_or(10.0))
            } else {
                None
            },
            max_p99_pct: self.max_p99_pct,
            max_mean_pct: self.max_mean_pct,
        }
    }
}

fn parse_pct(args: &[String], i: &mut usize, flag: &str) -> Result<f64, String> {
    let raw = args
        .get(*i + 1)
        .ok_or_else(|| format!("{flag} requires a value"))?;
    let val: f64 = raw
        .parse()
        .map_err(|_| format!("invalid {flag} value '{raw}'"))?;
    if !val.is_finite() || val < 0.0 {
        return Err(format!("{flag} must be finite and >= 0, got {val}"));
    }
    *i += 2;
    Ok(val)
}

/// Parses `inferprobe compare <baseline.json> <candidate.json> [--max-regression-pct P] [--json]`.
pub fn parse_compare(args: &[String]) -> Result<CompareArgs, String> {
    let (mut files, mut max_reg, mut max_p99, mut max_mean, mut json, mut i) =
        (Vec::new(), None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-regression-pct" => {
                max_reg = Some(parse_pct(args, &mut i, "--max-regression-pct")?)
            }
            "--max-p99-pct" => max_p99 = Some(parse_pct(args, &mut i, "--max-p99-pct")?),
            "--max-mean-pct" => max_mean = Some(parse_pct(args, &mut i, "--max-mean-pct")?),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown compare flag '{other}'"))
            }
            path => {
                files.push(path.to_string());
                i += 1;
            }
        }
    }
    if files.len() < 2 {
        return Err("compare requires <baseline.json> <candidate.json>".into());
    }
    if files.len() > 2 {
        return Err(format!("unexpected compare argument '{}'", files[2]));
    }
    Ok(CompareArgs {
        baseline_file: files.remove(0),
        candidate_file: files.remove(0),
        max_regression_pct: max_reg,
        max_p99_pct: max_p99,
        max_mean_pct: max_mean,
        json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_compare_valid_and_defaults() {
        let def = parse_compare(&s(&["a.json", "b.json"])).expect("defaults");
        assert!(!def.json && def.policy().max_regression_pct == Some(10.0));
        let custom = parse_compare(&s(&[
            "--json",
            "a.json",
            "--max-regression-pct",
            "5.5",
            "b.json",
        ]))
        .expect("custom flags");
        assert!(
            custom.json && custom.baseline_file == "a.json" && custom.candidate_file == "b.json"
        );
        assert_eq!(custom.policy().max_regression_pct, Some(5.5));
    }

    #[test]
    fn test_parse_compare_rejects_invalid_inputs() {
        for bad in [
            &["a.json"][..],
            &["a.json", "b.json", "c.json"],
            &["a.json", "b.json", "--unknown"],
            &["a.json", "b.json", "--max-regression-pct"],
            &["a.json", "b.json", "--max-regression-pct", "-1"],
            &["a.json", "b.json", "--max-regression-pct", "NaN"],
        ] {
            assert!(
                parse_compare(&s(bad)).is_err(),
                "expected err for {:?}",
                bad
            );
        }
    }
}
