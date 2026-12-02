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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{parse_cli_args, CliCommand};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn test_parse_flame_fold_valid_and_dispatch() {
        let basic = parse_flame_fold(&s(&["trace.json"])).unwrap();
        assert_eq!(basic.trace_file, "trace.json");
        assert!(basic.out_file.is_none());

        let full = parse_cli_args(&s(&[
            "inferprobe",
            "flame-fold",
            "--out",
            "stacks.folded",
            "trace.json",
        ]))
        .unwrap();
        assert_eq!(
            full,
            CliCommand::FlameFold(FlameFoldArgs {
                trace_file: "trace.json".into(),
                out_file: Some("stacks.folded".into()),
            })
        );
    }

    #[test]
    fn test_parse_flame_fold_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["--out", "a.folded"],
            &["t.json", "--out"],
            &["t.json", "--out", ""],
            &["t.json", "--out", "--bogus"],
            &["t.json", "--out", "a.folded", "--out", "b.folded"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_flame_fold(&s(bad)).is_err(), "expected err: {bad:?}");
        }
    }
}
