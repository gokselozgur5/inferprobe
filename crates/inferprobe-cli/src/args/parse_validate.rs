//! CLI argument parser for validate subcommand.

/// Parsed arguments for `inferprobe validate`.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidateArgs {
    pub trace_file: String,
    pub json: bool,
}

/// Parses `inferprobe validate <trace.json> [--json]`.
pub fn parse_validate(args: &[String]) -> Result<ValidateArgs, String> {
    let (trace_file, json) = super::parse_input_json_args(args, "validate", "<trace.json>")?;
    Ok(ValidateArgs { trace_file, json })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{parse_cli_args, CliCommand};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_validate_valid_and_dispatch() {
        let def = parse_validate(&s(&["trace.json"])).expect("defaults");
        assert_eq!(
            def,
            ValidateArgs {
                trace_file: "trace.json".into(),
                json: false
            }
        );
        let cmd = parse_cli_args(&s(&["inferprobe", "validate", "--json", "t.json"]))
            .expect("dispatches validate");
        assert_eq!(
            cmd,
            CliCommand::Validate(ValidateArgs {
                trace_file: "t.json".into(),
                json: true
            })
        );
    }

    #[test]
    fn test_parse_validate_rejects_invalid_flags_and_positionals() {
        for bad in [
            &[][..],
            &["--json"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_validate(&s(bad)).is_err(), "expected err for {bad:?}");
        }
    }
}
