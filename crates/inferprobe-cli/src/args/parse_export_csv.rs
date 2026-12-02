//! CLI argument parser for export-csv subcommand.

/// Parsed arguments for `inferprobe export-csv`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportCsvArgs {
    pub trace_file: String,
    pub out_file: Option<String>,
}

/// Parses `inferprobe export-csv <trace.json> [--out <path.csv>]`.
pub fn parse_export_csv(args: &[String]) -> Result<ExportCsvArgs, String> {
    let (mut trace_file, mut out_file, mut i) = (None, None, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--out" if out_file.is_some() => return Err("duplicate flag '--out'".into()),
            "--out" => {
                let path = args.get(i + 1).ok_or("--out requires a file path")?;
                if path.is_empty() || path.starts_with('-') {
                    return Err(format!("invalid --out path '{path}'"));
                }
                out_file = Some(path.clone());
                i += 2;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown export-csv flag '{other}'"))
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected export-csv argument '{path}'"))
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("export-csv requires <trace.json>")?;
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
