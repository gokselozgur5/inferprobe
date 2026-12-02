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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::parse_cli_args;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_doctor_valid_flags() {
        assert_eq!(
            parse_doctor(&[]).unwrap(),
            CliCommand::Doctor { json: false }
        );
        assert_eq!(
            parse_doctor(&s(&["--json"])).unwrap(),
            CliCommand::Doctor { json: true }
        );
        assert_eq!(
            parse_cli_args(&s(&["inferprobe", "doctor", "--json"])).unwrap(),
            CliCommand::Doctor { json: true }
        );
    }

    #[test]
    fn test_parse_doctor_rejects_unknown_duplicate_and_positional() {
        for bad in [
            &["--json", "--json"][..],
            &["--bogus"],
            &["extra"],
            &["--json", "extra"],
        ] {
            assert!(parse_doctor(&s(bad)).is_err(), "expected err for {:?}", bad);
        }
    }
}
