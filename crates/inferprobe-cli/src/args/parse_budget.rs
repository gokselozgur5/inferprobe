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
