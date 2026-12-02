//! CLI argument parser for merge-traces subcommand.

/// Parsed arguments for `inferprobe merge-traces`.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeTracesArgs {
    pub input_files: Vec<String>,
    pub out_file: Option<String>,
    pub json: bool,
}

/// Parses `inferprobe merge-traces <input1.json> <input2.json> [more...] [--out <path>] [--json]`.
pub fn parse_merge_traces(args: &[String]) -> Result<MergeTracesArgs, String> {
    let (mut input_files, mut out_file, mut json, mut i) = (Vec::new(), None, false, 0);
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
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown merge-traces flag '{other}'"))
            }
            path => {
                input_files.push(path.to_string());
                i += 1;
            }
        }
    }
    if input_files.len() < 2 {
        return Err("merge-traces requires at least 2 input trace files".into());
    }
    Ok(MergeTracesArgs {
        input_files,
        out_file,
        json,
    })
}
