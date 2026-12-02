//! CLI argument parser for flame-fold subcommand.

/// Parsed arguments for `inferprobe flame-fold`.
#[derive(Debug, Clone, PartialEq)]
pub struct FlameFoldArgs {
    pub trace_file: String,
    pub out_file: Option<String>,
}

/// Parses `inferprobe flame-fold <trace.json> [--out <path.folded>]`.
pub fn parse_flame_fold(args: &[String]) -> Result<FlameFoldArgs, String> {
    let (trace_file, out_file) = super::parse_trace_out_args(args, "flame-fold")?;
    Ok(FlameFoldArgs {
        trace_file,
        out_file,
    })
}
