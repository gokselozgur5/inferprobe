//! CLI argument parser for export-csv subcommand.

/// Parsed arguments for `inferprobe export-csv`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportCsvArgs {
    pub trace_file: String,
    pub out_file: Option<String>,
}

/// Parses `inferprobe export-csv <trace.json> [--out <path.csv>]`.
pub fn parse_export_csv(args: &[String]) -> Result<ExportCsvArgs, String> {
    let (trace_file, out_file) = super::parse_trace_out_args(args, "export-csv")?;
    Ok(ExportCsvArgs {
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
    fn test_parse_export_csv_valid_and_dispatch() {
        let basic = parse_export_csv(&s(&["trace.json"])).unwrap();
        assert_eq!(basic.trace_file, "trace.json");
        assert!(basic.out_file.is_none());

        let full = parse_cli_args(&s(&[
            "inferprobe",
            "export-csv",
            "--out",
            "out.csv",
            "trace.json",
        ]))
        .unwrap();
        assert_eq!(
            full,
            CliCommand::ExportCsv(ExportCsvArgs {
                trace_file: "trace.json".into(),
                out_file: Some("out.csv".into()),
            })
        );
    }

    #[test]
    fn test_parse_export_csv_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["--out", "a.csv"],
            &["t.json", "--out"],
            &["t.json", "--out", ""],
            &["t.json", "--out", "--bogus"],
            &["t.json", "--out", "a.csv", "--out", "b.csv"],
            &["t.json", "--bogus"],
            &["a.json", "b.json"],
        ] {
            assert!(parse_export_csv(&s(bad)).is_err(), "expected err: {bad:?}");
        }
    }
}
