//! CLI argument parser for rename-spans subcommand.

/// Parsed arguments for `inferprobe rename-spans`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameSpansArgs {
    pub trace_file: String,
    pub from_prefix: String,
    pub to_prefix: String,
    pub out_file: Option<String>,
    pub json: bool,
}

fn take_prefix(
    slot: &mut Option<String>,
    args: &[String],
    i: &mut usize,
    flag: &str,
    allow_empty: bool,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag '{flag}'"));
    }
    let val = args
        .get(*i + 1)
        .ok_or_else(|| format!("{flag} requires a value"))?;
    if val.is_empty() && !allow_empty {
        return Err(format!("{flag} must not be empty"));
    }
    if (!val.is_empty() && val.trim().is_empty())
        || val.chars().any(char::is_control)
        || val.starts_with("--")
    {
        return Err(format!("invalid {flag} value '{val}'"));
    }
    *slot = Some(val.clone());
    *i += 2;
    Ok(())
}

/// Parses `inferprobe rename-spans <trace.json> --from <prefix> --to <new> [--out <path>] [--json]`.
pub fn parse_rename_spans(args: &[String]) -> Result<RenameSpansArgs, String> {
    let (mut trace_file, mut from_prefix, mut to_prefix, mut out_file, mut json, mut i) =
        (None, None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--from" => take_prefix(&mut from_prefix, args, &mut i, "--from", false)?,
            "--to" => take_prefix(&mut to_prefix, args, &mut i, "--to", true)?,
            "--out" if out_file.is_some() => return Err("duplicate flag '--out'".into()),
            "--out" => {
                let p = args.get(i + 1).ok_or("--out requires a value")?;
                if p.is_empty() || p.starts_with('-') {
                    return Err(format!("invalid --out path '{p}'"));
                }
                out_file = Some(p.clone());
                i += 2;
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown rename-spans flag '{other}'"))
            }
            p if trace_file.is_some() => {
                return Err(format!("unexpected rename-spans argument '{p}'"))
            }
            p => (trace_file, i) = (Some(p.to_string()), i + 1),
        }
    }
    Ok(RenameSpansArgs {
        trace_file: trace_file.ok_or("rename-spans requires <trace.json>")?,
        from_prefix: from_prefix.ok_or("rename-spans requires --from <prefix>")?,
        to_prefix: to_prefix.ok_or("rename-spans requires --to <new>")?,
        out_file,
        json,
    })
}
