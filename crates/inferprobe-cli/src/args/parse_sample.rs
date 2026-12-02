//! CLI argument parser for sample subcommand.

/// Parsed arguments for `inferprobe sample`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SampleArgs {
    pub trace_file: String,
    pub every: usize,
    pub out_file: Option<String>,
    pub json: bool,
}

/// Parses `inferprobe sample <trace.json> --every N [--out <path>] [--json]`.
pub fn parse_sample(args: &[String]) -> Result<SampleArgs, String> {
    let (mut trace_file, mut every, mut out_file, mut json, mut i) = (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--every" if every.is_some() => return Err("duplicate flag '--every'".into()),
            "--every" => every = Some(super::parse_pos_usize(args, &mut i, "--every")?),
            "--out" => super::parse_out_flag(&mut out_file, args, &mut i)?,
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown sample flag '{other}'"))
            }
            p if trace_file.is_some() => return Err(format!("unexpected sample argument '{p}'")),
            p => (trace_file, i) = (Some(p.to_string()), i + 1),
        }
    }
    Ok(SampleArgs {
        trace_file: trace_file.ok_or("sample requires <trace.json>")?,
        every: every.ok_or("sample requires --every <N>")?,
        out_file,
        json,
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
    fn test_parse_sample_valid_flags_and_dispatch() {
        let min = parse_sample(&s(&["t.json", "--every", "2"])).unwrap();
        assert_eq!(
            min,
            SampleArgs {
                trace_file: "t.json".into(),
                every: 2,
                out_file: None,
                json: false
            }
        );
        let full = parse_cli_args(&s(&[
            "inferprobe",
            "sample",
            "--json",
            "--every",
            "5",
            "t.json",
            "--out",
            "s.json",
        ]))
        .unwrap();
        assert_eq!(
            full,
            CliCommand::Sample(SampleArgs {
                trace_file: "t.json".into(),
                every: 5,
                out_file: Some("s.json".into()),
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_sample_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["t.json"],
            &["--every", "2"],
            &["t.json", "--every"],
            &["t.json", "--every", "0"],
            &["t.json", "--every", "-1"],
            &["t.json", "--every", "1.5"],
            &["t.json", "--every", "1", "--every", "2"],
            &["t.json", "--every", "2", "--out"],
            &["t.json", "--every", "2", "--out", ""],
            &["t.json", "--every", "2", "--out", "--json"],
            &["t.json", "--every", "2", "--out", "a", "--out", "b"],
            &["t.json", "--every", "2", "--json", "--json"],
            &["t.json", "--every", "2", "--bogus"],
            &["a.json", "b.json", "--every", "2"],
        ] {
            assert!(parse_sample(&s(bad)).is_err(), "expected err: {bad:?}");
        }
    }
}
