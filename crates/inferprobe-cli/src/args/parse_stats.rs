//! CLI argument parser for stats subcommand.

use super::types::CliCommand;

/// Parses `inferprobe stats <input.json> [--json]`.
pub fn parse_stats(args: &[String]) -> Result<CliCommand, String> {
    let (mut input_file, mut json) = (None, false);
    for arg in args {
        match arg.as_str() {
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => json = true,
            other if other.starts_with('-') => return Err(format!("unknown stats flag '{other}'")),
            path if input_file.is_some() => {
                return Err(format!("unexpected stats argument '{path}'"))
            }
            path => input_file = Some(path.to_string()),
        }
    }
    let input_file = input_file.ok_or("stats requires <input.json>")?;
    Ok(CliCommand::Stats { input_file, json })
}
