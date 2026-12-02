//! CLI argument parser for export-csv subcommand.

/// Parsed arguments for `inferprobe export-csv`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportCsvArgs {
    pub trace_file: String,
    pub out_file: Option<String>,
}

/// Parses `inferprobe export-csv <trace.json> [--out <path.csv>]`.
pub fn parse_export_csv(args: &[String]) -> Result<ExportCsvArgs, String> {
    let (mut trace_file, mut out_file, mut i) = (None, None, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--out" if out_file.is_some() => return Err("duplicate flag '--out'".into()),
            "--out" => {
                let path = args.get(i + 1).ok_or("--out requires a file path")?;
                if path.is_empty() || path.starts_with('-') {
                    return Err(format!("invalid --out path '{path}'"));
                }
                out_file = Some(path.clone());
                i += 2;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown export-csv flag '{other}'"))
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected export-csv argument '{path}'"))
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("export-csv requires <trace.json>")?;
    Ok(ExportCsvArgs {
        trace_file,
        out_file,
    })
}
