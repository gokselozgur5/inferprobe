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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::parse_cli_args;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_stats_valid_args() {
        assert_eq!(
            parse_stats(&s(&["lat.json"])).unwrap(),
            CliCommand::Stats {
                input_file: "lat.json".into(),
                json: false
            }
        );
        assert_eq!(
            parse_stats(&s(&["--json", "lat.json"])).unwrap(),
            CliCommand::Stats {
                input_file: "lat.json".into(),
                json: true
            }
        );
        assert_eq!(
            parse_cli_args(&s(&["inferprobe", "stats", "lat.json", "--json"])).unwrap(),
            CliCommand::Stats {
                input_file: "lat.json".into(),
                json: true
            }
        );
    }

    #[test]
    fn test_parse_stats_rejects_invalid_flags_and_positionals() {
        for bad in [
            &[][..],
            &["--json"],
            &["lat.json", "--json", "--json"],
            &["lat.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_stats(&s(bad)).is_err(), "expected err for {bad:?}");
        }
    }
}
