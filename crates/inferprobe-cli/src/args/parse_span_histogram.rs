//! CLI argument parser for span-histogram subcommand.

/// Parsed arguments for `inferprobe span-histogram`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpanHistogramArgs {
    pub trace_file: String,
    pub name: String,
    pub bins: usize,
    pub json: bool,
}

/// Parses `inferprobe span-histogram <trace.json> --name <span_name> [--bins N] [--json]`.
pub fn parse_span_histogram(args: &[String]) -> Result<SpanHistogramArgs, String> {
    let (mut trace_file, mut name, mut bins, mut json, mut i) = (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--name" => super::parse_text_flag(&mut name, args, &mut i, "--name", false)?,
            "--bins" if bins.is_some() => return Err("duplicate flag '--bins'".into()),
            "--bins" => bins = Some(super::parse_pos_usize(args, &mut i, "--bins")?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => {
                return Err(format!("unknown span-histogram flag '{other}'"))
            }
            p if trace_file.is_some() => {
                return Err(format!("unexpected span-histogram argument '{p}'"))
            }
            p => (trace_file, i) = (Some(p.to_string()), i + 1),
        }
    }
    Ok(SpanHistogramArgs {
        trace_file: trace_file.ok_or("span-histogram requires <trace.json>")?,
        name: name.ok_or("span-histogram requires --name <span_name>")?,
        bins: bins.unwrap_or(10),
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
    fn test_parse_span_histogram_valid_and_dispatch() {
        let def = parse_span_histogram(&s(&["trace.json", "--name", "infer"])).expect("defaults");
        assert_eq!(
            def,
            SpanHistogramArgs {
                trace_file: "trace.json".into(),
                name: "infer".into(),
                bins: 10,
                json: false,
            }
        );
        let full = parse_cli_args(&s(&[
            "inferprobe",
            "span-histogram",
            "--json",
            "--bins",
            "5",
            "t.json",
            "--name",
            "conv1",
        ]))
        .expect("dispatches span-histogram");
        assert_eq!(
            full,
            CliCommand::SpanHistogram(SpanHistogramArgs {
                trace_file: "t.json".into(),
                name: "conv1".into(),
                bins: 5,
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_span_histogram_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["t.json"],
            &["--name", "infer"],
            &["t.json", "--name"],
            &["t.json", "--name", ""],
            &["t.json", "--name", "  "],
            &["t.json", "--name", "a\n"],
            &["t.json", "--name", "--json"],
            &["t.json", "--name", "a", "--name", "b"],
            &["t.json", "--name", "a", "--bins"],
            &["t.json", "--name", "a", "--bins", "0"],
            &["t.json", "--name", "a", "--bins", "-1"],
            &["t.json", "--name", "a", "--bins", "1.5"],
            &["t.json", "--name", "a", "--bins", "1", "--bins", "2"],
            &["t.json", "--name", "a", "--json", "--json"],
            &["t.json", "--name", "a", "--bogus"],
            &["a.json", "b.json", "--name", "a"],
        ] {
            assert!(
                parse_span_histogram(&s(bad)).is_err(),
                "expected err: {bad:?}"
            );
        }
    }
}
