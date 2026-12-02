//! CLI argument parser for slice-trace subcommand.

/// Parsed arguments for `inferprobe slice-trace`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SliceTraceArgs {
    pub trace_file: String,
    pub start_us: Option<u64>,
    pub end_us: Option<u64>,
    pub out_file: Option<String>,
    pub json: bool,
}

fn take_flag<'a, T>(
    slot: &Option<T>,
    args: &'a [String],
    i: &mut usize,
    flag: &str,
) -> Result<&'a str, String> {
    if slot.is_some() {
        return Err(format!("duplicate flag '{flag}'"));
    }
    let val = args
        .get(*i + 1)
        .ok_or_else(|| format!("{flag} requires a value"))?;
    *i += 2;
    Ok(val)
}

fn set_u64(
    slot: &mut Option<u64>,
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<(), String> {
    let raw = take_flag(slot, args, i, flag)?;
    *slot = Some(
        raw.parse::<u64>()
            .map_err(|_| format!("invalid {flag} value '{raw}'"))?,
    );
    Ok(())
}

/// Parses `inferprobe slice-trace <trace.json> [--start-us S] [--end-us E] [--out <path>] [--json]`.
pub fn parse_slice_trace(args: &[String]) -> Result<SliceTraceArgs, String> {
    let (mut trace_file, mut start_us, mut end_us, mut out_file, mut json, mut i) =
        (None, None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--start-us" => set_u64(&mut start_us, args, &mut i, "--start-us")?,
            "--end-us" => set_u64(&mut end_us, args, &mut i, "--end-us")?,
            "--out" => {
                let p = take_flag(&out_file, args, &mut i, "--out")?;
                if p.is_empty() || p.starts_with('-') {
                    return Err(format!("invalid --out path '{p}'"));
                }
                out_file = Some(p.to_string());
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown slice-trace flag '{other}'"))
            }
            p if trace_file.is_some() => {
                return Err(format!("unexpected slice-trace argument '{p}'"))
            }
            p => (trace_file, i) = (Some(p.to_string()), i + 1),
        }
    }
    let trace_file = trace_file.ok_or("slice-trace requires <trace.json>")?;
    if start_us.is_none() && end_us.is_none() {
        return Err("slice-trace requires --start-us or --end-us".into());
    }
    if let (Some(s), Some(e)) = (start_us, end_us) {
        if s > e {
            return Err(format!("--start-us ({s}) must be <= --end-us ({e})"));
        }
    }
    Ok(SliceTraceArgs {
        trace_file,
        start_us,
        end_us,
        out_file,
        json,
    })
}
