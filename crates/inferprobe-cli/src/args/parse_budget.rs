//! CLI argument parser for budget subcommand.

use inferprobe_core::BudgetPolicy;

/// Parsed arguments for `inferprobe budget`.
#[derive(Debug, Clone, PartialEq)]
pub struct BudgetArgs {
    pub report_file: String,
    pub policy: BudgetPolicy,
    pub json: bool,
}

fn set_limit(
    slot: &mut Option<f64>,
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag '{flag}'"));
    }
    *slot = Some(super::parse_nonneg_flag(args, i, flag)?);
    Ok(())
}

/// Parses `inferprobe budget <report.json> [--max-p50-ms X] [--max-p95-ms Y] [--max-p99-ms Z] [--max-rss-mb M] [--json]`.
pub fn parse_budget(args: &[String]) -> Result<BudgetArgs, String> {
    let (mut report_file, mut policy, mut json, mut i) = (None, BudgetPolicy::default(), false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-p50-ms" => set_limit(&mut policy.max_p50_ms, args, &mut i, "--max-p50-ms")?,
            "--max-p95-ms" => set_limit(&mut policy.max_p95_ms, args, &mut i, "--max-p95-ms")?,
            "--max-p99-ms" => set_limit(&mut policy.max_p99_ms, args, &mut i, "--max-p99-ms")?,
            "--max-rss-mb" => set_limit(&mut policy.max_rss_mb, args, &mut i, "--max-rss-mb")?,
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown budget flag '{other}'"))
            }
            path if report_file.is_some() => {
                return Err(format!("unexpected budget argument '{path}'"))
            }
            path => {
                report_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let report_file = report_file.ok_or("budget requires <report.json>")?;
    if policy.is_empty() {
        return Err(
            "budget requires at least one threshold (--max-p50-ms, --max-p95-ms, --max-p99-ms, or --max-rss-mb)"
                .into(),
        );
    }
    Ok(BudgetArgs {
        report_file,
        policy,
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
    fn test_parse_budget_valid_flags_and_dispatch() {
        let one = parse_budget(&s(&["r.json", "--max-p99-ms", "12.5"])).unwrap();
        assert!(!one.json && one.report_file == "r.json" && one.policy.max_p99_ms == Some(12.5));

        let all = parse_cli_args(&s(&[
            "inferprobe",
            "budget",
            "--json",
            "--max-p50-ms",
            "1.0",
            "r.json",
            "--max-p95-ms",
            "2.0",
            "--max-p99-ms",
            "3.0",
            "--max-rss-mb",
            "64",
        ]))
        .unwrap();
        assert_eq!(
            all,
            CliCommand::Budget(BudgetArgs {
                report_file: "r.json".into(),
                policy: BudgetPolicy {
                    max_p50_ms: Some(1.0),
                    max_p95_ms: Some(2.0),
                    max_p99_ms: Some(3.0),
                    max_rss_mb: Some(64.0),
                },
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_budget_rejects_invalid_and_empty_policies() {
        for bad in [
            &[][..],
            &["r.json"],
            &["r.json", "--json"],
            &["--max-p99-ms", "5"],
            &["r.json", "--max-p99-ms"],
            &["r.json", "--max-p99-ms", "-1"],
            &["r.json", "--max-rss-mb", "NaN"],
            &["r.json", "--max-p50-ms", "1", "--max-p50-ms", "2"],
            &["r.json", "--max-p95-ms", "1", "--json", "--json"],
            &["r.json", "--max-p99-ms", "1", "--bogus"],
            &["a.json", "b.json", "--max-p99-ms", "1"],
        ] {
            assert!(parse_budget(&s(bad)).is_err(), "expected err for {bad:?}");
        }
    }
}
