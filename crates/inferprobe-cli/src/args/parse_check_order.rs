//! CLI argument parser for check-order subcommand.

/// Parsed arguments for `inferprobe check-order`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckOrderArgs {
    pub trace_file: String,
    pub json: bool,
}

/// Parses `inferprobe check-order <trace.json> [--json]`.
pub fn parse_check_order(args: &[String]) -> Result<CheckOrderArgs, String> {
    let (trace_file, json) = super::parse_input_json_args(args, "check-order", "<trace.json>")?;
    Ok(CheckOrderArgs { trace_file, json })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{parse_cli_args, CliCommand};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_check_order_valid_and_dispatch() {
        let def = parse_check_order(&s(&["trace.json"])).expect("defaults");
        assert_eq!(
            def,
            CheckOrderArgs {
                trace_file: "trace.json".into(),
                json: false,
            }
        );
        let cmd = parse_cli_args(&s(&["inferprobe", "check-order", "--json", "t.json"]))
            .expect("dispatches check-order");
        assert_eq!(
            cmd,
            CliCommand::CheckOrder(CheckOrderArgs {
                trace_file: "t.json".into(),
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_check_order_rejects_invalid_flags_and_positionals() {
        for bad in [
            &[][..],
            &["--json"],
            &["t.json", "--json", "--json"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(
                parse_check_order(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
