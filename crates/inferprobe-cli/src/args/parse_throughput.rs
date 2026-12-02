//! CLI argument parser for throughput subcommand.

/// Parsed arguments for `inferprobe throughput`.
#[derive(Debug, Clone, PartialEq)]
pub struct ThroughputArgs {
    pub trace_file: String,
    pub min_ops_per_sec: Option<f64>,
    pub json: bool,
}

/// Parses `inferprobe throughput <trace.json> [--min-ops-sec X] [--json]`.
pub fn parse_throughput(args: &[String]) -> Result<ThroughputArgs, String> {
    let (mut trace_file, mut min_ops_per_sec, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--min-ops-sec" => {
                super::set_nonneg_flag(&mut min_ops_per_sec, args, &mut i, "--min-ops-sec")?
            }
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown throughput flag '{other}'"))
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected throughput argument '{path}'"))
            }
            path => (trace_file, i) = (Some(path.to_string()), i + 1),
        }
    }
    Ok(ThroughputArgs {
        trace_file: trace_file.ok_or("throughput requires <trace.json>")?,
        min_ops_per_sec,
        json,
    })
}
