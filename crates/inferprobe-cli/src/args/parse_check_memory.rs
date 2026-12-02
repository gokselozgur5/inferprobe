//! CLI argument parser for check-memory subcommand.

/// Parsed arguments for `inferprobe check-memory`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckMemoryArgs {
    pub trace_file: String,
    pub max_rss_kb: Option<u64>,
    pub max_growth_kb: Option<u64>,
    pub json: bool,
}

fn set_mb_as_kb(
    slot: &mut Option<u64>,
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag '{flag}'"));
    }
    let mb = super::parse_nonneg_flag(args, i, flag)?;
    let kb = mb * 1024.0;
    if !kb.is_finite() || kb > (u64::MAX as f64) {
        return Err(format!("{flag} value '{mb}' exceeds KB range"));
    }
    *slot = Some(kb.round() as u64);
    Ok(())
}

/// Parses `inferprobe check-memory <trace.json> [--max-rss-mb M] [--max-growth-mb G] [--json]`.
pub fn parse_check_memory(args: &[String]) -> Result<CheckMemoryArgs, String> {
    let (mut trace_file, mut max_rss_kb, mut max_growth_kb, mut json, mut i) =
        (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--max-rss-mb" => set_mb_as_kb(&mut max_rss_kb, args, &mut i, "--max-rss-mb")?,
            "--max-growth-mb" => set_mb_as_kb(&mut max_growth_kb, args, &mut i, "--max-growth-mb")?,
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown check-memory flag '{other}'"))
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected check-memory argument '{path}'"))
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("check-memory requires <trace.json>")?;
    if max_rss_kb.is_none() && max_growth_kb.is_none() {
        return Err("check-memory requires --max-rss-mb or --max-growth-mb".into());
    }
    Ok(CheckMemoryArgs {
        trace_file,
        max_rss_kb,
        max_growth_kb,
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
    fn test_parse_check_memory_valid_flags_and_dispatch() {
        let one = parse_check_memory(&s(&["t.json", "--max-rss-mb", "32.5"])).unwrap();
        assert_eq!(one.max_rss_kb, Some(33_280));
        assert!(one.max_growth_kb.is_none() && !one.json);

        let full = parse_cli_args(&s(&[
            "inferprobe",
            "check-memory",
            "--json",
            "--max-growth-mb",
            "4",
            "t.json",
            "--max-rss-mb",
            "64",
        ]))
        .unwrap();
        assert_eq!(
            full,
            CliCommand::CheckMemory(CheckMemoryArgs {
                trace_file: "t.json".into(),
                max_rss_kb: Some(65_536),
                max_growth_kb: Some(4_096),
                json: true,
            })
        );
    }

    #[test]
    fn test_parse_check_memory_rejects_invalid_inputs() {
        for bad in [
            &[][..],
            &["t.json"],
            &["t.json", "--json"],
            &["--max-rss-mb", "5"],
            &["t.json", "--max-rss-mb"],
            &["t.json", "--max-growth-mb", "-1"],
            &["t.json", "--max-rss-mb", "NaN"],
            &["t.json", "--max-rss-mb", "1e20"],
            &["t.json", "--max-rss-mb", "1", "--max-rss-mb", "2"],
            &["t.json", "--max-growth-mb", "1", "--max-growth-mb", "2"],
            &["t.json", "--max-rss-mb", "1", "--json", "--json"],
            &["t.json", "--max-rss-mb", "1", "--bogus"],
            &["a.json", "b.json", "--max-rss-mb", "1"],
        ] {
            assert!(
                parse_check_memory(&s(bad)).is_err(),
                "expected err for {bad:?}"
            );
        }
    }
}
