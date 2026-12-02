//! CLI argument parser for check-memory subcommand.

/// Parsed arguments for `inferprobe check-memory`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckMemoryArgs {
    pub trace_file: String,
    pub max_rss_kb: Option<u64>,
    pub max_growth_kb: Option<u64>,
    pub json: bool,
}

fn set_mb_as_kb(
    slot: &mut Option<u64>,
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag '{flag}'"));
    }
    let mb = super::parse_nonneg_flag(args, i, flag)?;
    let kb = mb * 1024.0;
    if !kb.is_finite() || kb > (u64::MAX as f64) {
        return Err(format!("{flag} value '{mb}' exceeds KB range"));
    }
    *slot = Some(kb.round() as u64);
    Ok(())
}

/// Parses `inferprobe check-memory <trace.json> [--max-rss-mb M] [--max-growth-mb G] [--json]`.
pub fn parse_check_memory(args: &[String]) -> Result<CheckMemoryArgs, String> {
    let (mut trace_file, mut max_rss_kb, mut max_growth_kb, mut json, mut i) =
        (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-rss-mb" => set_mb_as_kb(&mut max_rss_kb, args, &mut i, "--max-rss-mb")?,
            "--max-growth-mb" => set_mb_as_kb(&mut max_growth_kb, args, &mut i, "--max-growth-mb")?,
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown check-memory flag '{other}'"))
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected check-memory argument '{path}'"))
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("check-memory requires <trace.json>")?;
    if max_rss_kb.is_none() && max_growth_kb.is_none() {
        return Err("check-memory requires --max-rss-mb or --max-growth-mb".into());
    }
    Ok(CheckMemoryArgs {
        trace_file,
        max_rss_kb,
        max_growth_kb,
        json,
    })
}
