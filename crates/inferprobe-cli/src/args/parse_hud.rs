//! CLI argument parser for hud subcommand.

use super::types::CliCommand;

/// Parses `inferprobe hud [--ticks N] [--json]`.
pub fn parse_hud(args: &[String]) -> Result<CliCommand, String> {
    let (mut ticks, mut json, mut i) = (None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--ticks" => {
                let s = args.get(i + 1).ok_or("--ticks requires a value")?;
                let v: usize = s.parse().map_err(|_| "invalid --ticks".to_string())?;
                if v == 0 {
                    return Err("--ticks must be >= 1".into());
                }
                ticks = Some(v);
                i += 2;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            other => return Err(format!("unknown hud flag '{}'", other)),
        }
    }
    Ok(CliCommand::Hud { ticks, json })
}
