//! CLI argument parser for filter-trace subcommand.

/// Parsed arguments for `inferprobe filter-trace`.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterTraceArgs {
    pub trace_file: String,
    pub min_duration_ms: Option<f64>,
    pub name_contains: Option<String>,
    pub out_file: Option<String>,
    pub json: bool,
}

fn take_val(args: &[String], i: &mut usize, flag: &str) -> Result<String, String> {
    let val = args
        .get(*i + 1)
        .ok_or_else(|| format!("{flag} requires a value"))?;
    if val.is_empty() {
        return Err(format!("{flag} must not be empty"));
    }
    *i += 2;
    Ok(val.clone())
}

/// Parses `inferprobe filter-trace <trace.json> [--min-ms X] [--name-contains S] [--out <path>] [--json]`.
pub fn parse_filter_trace(args: &[String]) -> Result<FilterTraceArgs, String> {
    let (mut trace_file, mut min_duration_ms, mut name_contains, mut out_file, mut json, mut i) =
        (None, None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--min-ms" => super::set_nonneg_flag(&mut min_duration_ms, args, &mut i, "--min-ms")?,
            "--name-contains" if name_contains.is_some() => {
                return Err("duplicate flag '--name-contains'".into())
            }
            "--name-contains" => name_contains = Some(take_val(args, &mut i, "--name-contains")?),
            "--out" if out_file.is_some() => return Err("duplicate flag '--out'".into()),
            "--out" => {
                let p = take_val(args, &mut i, "--out")?;
                if p.starts_with('-') {
                    return Err(format!("invalid --out path '{p}'"));
                }
                out_file = Some(p);
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown filter-trace flag '{other}'"))
            }
            p if trace_file.is_some() => {
                return Err(format!("unexpected filter-trace argument '{p}'"))
            }
            p => {
                trace_file = Some(p.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("filter-trace requires <trace.json>")?;
    if min_duration_ms.is_none() && name_contains.is_none() {
        return Err("filter-trace requires --min-ms or --name-contains".into());
    }
    Ok(FilterTraceArgs {
        trace_file,
        min_duration_ms,
        name_contains,
        out_file,
        json,
    })
}
