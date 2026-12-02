//! CLI argument parser for doctor subcommand.

use super::types::CliCommand;

/// Parses `inferprobe doctor [--json]`.
pub fn parse_doctor(args: &[String]) -> Result<CliCommand, String> {
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => json = true,
            other if other.starts_with('-') => {
                return Err(format!("unknown doctor flag '{}'", other));
            }
            other => return Err(format!("unexpected doctor argument '{}'", other)),
        }
    }
    Ok(CliCommand::Doctor { json })
}
