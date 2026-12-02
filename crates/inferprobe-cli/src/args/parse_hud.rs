//! CLI argument parser for hud subcommand.

use super::types::CliCommand;

fn flag_val<'a>(args: &'a [String], i: usize, name: &str) -> Result<&'a str, String> {
    args.get(i + 1)
        .map(String::as_str)
        .ok_or_else(|| format!("{} requires a value", name))
}

/// Parses `inferprobe hud [--ticks N] [--interval-ms MS] [--pid PID] [--json]`.
pub fn parse_hud(args: &[String]) -> Result<CliCommand, String> {
    let (mut ticks, mut interval_ms, mut pid, mut json, mut i) = (None, 500u64, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--ticks" => {
                let v: usize = flag_val(args, i, "--ticks")?
                    .parse()
                    .map_err(|_| "invalid --ticks".to_string())?;
                if v == 0 {
                    return Err("--ticks must be >= 1".into());
                }
                ticks = Some(v);
                i += 2;
            }
            "--interval-ms" => {
                interval_ms = flag_val(args, i, "--interval-ms")?
                    .parse()
                    .map_err(|_| "invalid --interval-ms".to_string())?;
                i += 2;
            }
            "--pid" => {
                pid = Some(
                    flag_val(args, i, "--pid")?
                        .parse()
                        .map_err(|_| "invalid --pid".to_string())?,
                );
                i += 2;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            other => return Err(format!("unknown hud flag '{}'", other)),
        }
    }
    Ok(CliCommand::Hud {
        ticks,
        interval_ms,
        pid,
        json,
    })
}
