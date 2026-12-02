//! Main CLI argument router.

pub mod parse_budget;
pub mod parse_cardinality;
pub mod parse_check_count;
pub mod parse_check_diff;
pub mod parse_check_gap;
pub mod parse_check_memory;
pub mod parse_check_names;
pub mod parse_check_order;
pub mod parse_check_total;
pub mod parse_check_trace;
pub mod parse_compare;
pub mod parse_concurrency_peak;
pub mod parse_diff_traces;
pub mod parse_doctor;
pub mod parse_export_csv;
pub mod parse_filter_trace;
pub mod parse_flame_fold;
pub mod parse_gaps;
pub mod parse_group_by;
pub mod parse_hud;
pub mod parse_merge_traces;
pub mod parse_rename_spans;
pub mod parse_report_ingest;
pub mod parse_run;
pub mod parse_sample;
pub mod parse_slice_trace;
pub mod parse_sort_trace;
pub mod parse_span_histogram;
pub mod parse_stats;
pub mod parse_summary;
pub mod parse_tail_latency;
pub mod parse_throughput;
pub mod parse_timeline;
pub mod parse_top;
pub mod parse_validate;
pub mod types;

pub use types::CliCommand;

use parse_budget::parse_budget;
use parse_cardinality::parse_cardinality;
use parse_check_count::parse_check_count;
use parse_check_diff::parse_check_diff;
use parse_check_gap::parse_check_gap;
use parse_check_memory::parse_check_memory;
use parse_check_names::parse_check_names;
use parse_check_order::parse_check_order;
use parse_check_total::parse_check_total;
use parse_check_trace::parse_check_trace;
use parse_compare::parse_compare;
use parse_concurrency_peak::parse_concurrency_peak;
use parse_diff_traces::parse_diff_traces;
use parse_doctor::parse_doctor;
use parse_export_csv::parse_export_csv;
use parse_filter_trace::parse_filter_trace;
use parse_flame_fold::parse_flame_fold;
use parse_gaps::parse_gaps;
use parse_group_by::parse_group_by;
use parse_hud::parse_hud;
use parse_merge_traces::parse_merge_traces;
use parse_rename_spans::parse_rename_spans;
use parse_report_ingest::{parse_ingest, parse_report};
use parse_run::parse_run;
use parse_sample::parse_sample;
use parse_slice_trace::parse_slice_trace;
use parse_sort_trace::parse_sort_trace;
use parse_span_histogram::parse_span_histogram;
use parse_stats::parse_stats;
use parse_summary::parse_summary;
use parse_tail_latency::parse_tail_latency;
use parse_throughput::parse_throughput;
use parse_timeline::parse_timeline;
use parse_top::parse_top;
use parse_validate::parse_validate;

pub fn parse_cli_args(args: &[String]) -> Result<CliCommand, String> {
    if args.len() < 2 {
        return Ok(CliCommand::Help);
    }
    match args[1].as_str() {
        "bench" => parse_bench(&args[2..]),
        "budget" => parse_budget(&args[2..]).map(CliCommand::Budget),
        "cardinality" => parse_cardinality(&args[2..]).map(CliCommand::Cardinality),
        "check-count" => parse_check_count(&args[2..]).map(CliCommand::CheckCount),
        "check-diff" => parse_check_diff(&args[2..]).map(CliCommand::CheckDiff),
        "check-gap" => parse_check_gap(&args[2..]).map(CliCommand::CheckGap),
        "check-memory" => parse_check_memory(&args[2..]).map(CliCommand::CheckMemory),
        "check-names" => parse_check_names(&args[2..]).map(CliCommand::CheckNames),
        "check-order" => parse_check_order(&args[2..]).map(CliCommand::CheckOrder),
        "check-total" => parse_check_total(&args[2..]).map(CliCommand::CheckTotal),
        "check-trace" => parse_check_trace(&args[2..]).map(CliCommand::CheckTrace),
        "compare" => parse_compare(&args[2..]).map(CliCommand::Compare),
        "concurrency-peak" => parse_concurrency_peak(&args[2..]).map(CliCommand::ConcurrencyPeak),
        "diff-traces" => parse_diff_traces(&args[2..]).map(CliCommand::DiffTraces),
        "export-csv" => parse_export_csv(&args[2..]).map(CliCommand::ExportCsv),
        "filter-trace" => parse_filter_trace(&args[2..]).map(CliCommand::FilterTrace),
        "flame-fold" => parse_flame_fold(&args[2..]).map(CliCommand::FlameFold),
        "gaps" => parse_gaps(&args[2..]).map(CliCommand::Gaps),
        "group-by" => parse_group_by(&args[2..]).map(CliCommand::GroupBy),
        "inspect" => parse_inspect(&args[2..]),
        "merge-traces" => parse_merge_traces(&args[2..]).map(CliCommand::MergeTraces),
        "rename-spans" => parse_rename_spans(&args[2..]).map(CliCommand::RenameSpans),
        "sample" => parse_sample(&args[2..]).map(CliCommand::Sample),
        "report" => parse_report(&args[2..]),
        "ingest" => parse_ingest(&args[2..]),
        "run" => parse_run(&args[2..]),
        "hw" => Ok(CliCommand::Hw),
        "doctor" => parse_doctor(&args[2..]),
        "stats" => parse_stats(&args[2..]),
        "slice-trace" => parse_slice_trace(&args[2..]).map(CliCommand::SliceTrace),
        "sort-trace" => parse_sort_trace(&args[2..]).map(CliCommand::SortTrace),
        "span-histogram" => parse_span_histogram(&args[2..]).map(CliCommand::SpanHistogram),
        "summary" => parse_summary(&args[2..]).map(CliCommand::Summary),
        "tail-latency" => parse_tail_latency(&args[2..]).map(CliCommand::TailLatency),
        "throughput" => parse_throughput(&args[2..]).map(CliCommand::Throughput),
        "timeline" => parse_timeline(&args[2..]).map(CliCommand::Timeline),
        "top" => parse_top(&args[2..]).map(CliCommand::Top),
        "validate" => parse_validate(&args[2..]).map(CliCommand::Validate),
        "hud" => parse_hud(&args[2..]),
        "-h" | "--help" | "help" => Ok(CliCommand::Help),
        other => Err(format!("unknown command '{}'", other)),
    }
}

fn parse_bench(args: &[String]) -> Result<CliCommand, String> {
    if let Some(sep) = args.iter().position(|a| a == "--") {
        return parse_bench_cmd(&args[..sep], &args[sep + 1..]);
    }
    let mut iterations = 100;
    let mut out_file = None;
    let mut chrome_trace_file = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--iterations" if i + 1 < args.len() => {
                iterations = args[i + 1].parse().unwrap_or(100);
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_file = Some(args[i + 1].clone());
                i += 2;
            }
            "--chrome-trace" if i + 1 < args.len() => {
                chrome_trace_file = Some(args[i + 1].clone());
                i += 2;
            }
            _ => i += 1,
        }
    }
    Ok(CliCommand::Bench {
        iterations,
        out_file,
        chrome_trace_file,
    })
}

fn parse_bench_cmd(flags: &[String], cmd_parts: &[String]) -> Result<CliCommand, String> {
    if cmd_parts.is_empty() {
        return Err("bench requires <cmd...> after '--'".into());
    }
    let (mut runs, mut max_p99_ms, mut json, mut i) = (10usize, None, false, 0);
    while i < flags.len() {
        match flags[i].as_str() {
            "--runs" if i + 1 < flags.len() => {
                runs = flags[i + 1]
                    .parse()
                    .map_err(|_| "invalid --runs".to_string())?;
                i += 2;
            }
            "--max-p99-ms" if i + 1 < flags.len() => {
                let v: f64 = flags[i + 1]
                    .parse()
                    .map_err(|_| "invalid --max-p99-ms".to_string())?;
                max_p99_ms = Some(v);
                i += 2;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            other => return Err(format!("unknown bench flag '{}'", other)),
        }
    }
    Ok(CliCommand::BenchCmd {
        cmd: cmd_parts[0].clone(),
        args: cmd_parts[1..].to_vec(),
        runs,
        max_p99_ms,
        json,
    })
}

fn parse_inspect(args: &[String]) -> Result<CliCommand, String> {
    if args.is_empty() {
        return Err("inspect requires <trace.json>".into());
    }
    Ok(CliCommand::Inspect {
        file: args[0].clone(),
    })
}

pub(crate) fn parse_nonneg_flag(args: &[String], i: &mut usize, flag: &str) -> Result<f64, String> {
    let raw = args
        .get(*i + 1)
        .ok_or_else(|| format!("{flag} requires a value"))?;
    let val: f64 = raw
        .parse()
        .map_err(|_| format!("invalid {flag} value '{raw}'"))?;
    if !val.is_finite() || val < 0.0 {
        return Err(format!("{flag} must be finite and >= 0, got {val}"));
    }
    *i += 2;
    Ok(val)
}

pub(crate) fn set_nonneg_flag(
    slot: &mut Option<f64>,
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag '{flag}'"));
    }
    *slot = Some(parse_nonneg_flag(args, i, flag)?);
    Ok(())
}

pub(crate) fn parse_pos_usize(args: &[String], i: &mut usize, flag: &str) -> Result<usize, String> {
    let raw = args
        .get(*i + 1)
        .ok_or_else(|| format!("{flag} requires a value"))?;
    let val: usize = raw
        .parse()
        .map_err(|_| format!("invalid {flag} value '{raw}'"))?;
    if val == 0 {
        return Err(format!("{flag} must be >= 1, got 0"));
    }
    *i += 2;
    Ok(val)
}

pub(crate) fn set_pos_usize(
    slot: &mut Option<usize>,
    args: &[String],
    i: &mut usize,
    flag: &str,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag '{flag}'"));
    }
    *slot = Some(parse_pos_usize(args, i, flag)?);
    Ok(())
}

pub(crate) fn parse_text_flag(
    slot: &mut Option<String>,
    args: &[String],
    i: &mut usize,
    flag: &str,
    allow_empty: bool,
) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag '{flag}'"));
    }
    let val = args
        .get(*i + 1)
        .ok_or_else(|| format!("{flag} requires a value"))?;
    if val.is_empty() && !allow_empty {
        return Err(format!("{flag} must not be empty"));
    }
    if (!val.is_empty() && val.trim().is_empty())
        || val.chars().any(char::is_control)
        || val.starts_with("--")
    {
        return Err(format!("invalid {flag} value '{val}'"));
    }
    *slot = Some(val.clone());
    *i += 2;
    Ok(())
}

pub(crate) fn parse_limit(args: &[String], i: &mut usize) -> Result<usize, String> {
    parse_pos_usize(args, i, "--limit")
}

pub(crate) fn parse_trace_limit_args(
    args: &[String],
    cmd: &str,
) -> Result<(String, usize, bool), String> {
    let (mut trace_file, mut limit, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--limit" if limit.is_some() => return Err("duplicate flag '--limit'".into()),
            "--limit" => limit = Some(parse_limit(args, &mut i)?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown {cmd} flag '{other}'"));
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected {cmd} argument '{path}'"));
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or_else(|| format!("{cmd} requires <trace.json>"))?;
    Ok((trace_file, limit.unwrap_or(10), json))
}

pub(crate) fn parse_input_json_args(
    args: &[String],
    cmd: &str,
    placeholder: &str,
) -> Result<(String, bool), String> {
    let (mut file, mut json) = (None, false);
    for arg in args {
        match arg.as_str() {
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => json = true,
            other if other.starts_with('-') => return Err(format!("unknown {cmd} flag '{other}'")),
            path if file.is_some() => return Err(format!("unexpected {cmd} argument '{path}'")),
            path => file = Some(path.to_string()),
        }
    }
    let file = file.ok_or_else(|| format!("{cmd} requires {placeholder}"))?;
    Ok((file, json))
}

pub(crate) fn parse_trace_nonneg_args(
    args: &[String],
    cmd: &str,
    flag: &str,
) -> Result<(String, f64, bool), String> {
    let (mut trace, mut val, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            a if a == flag => set_nonneg_flag(&mut val, args, &mut i, flag)?,
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            other if other.starts_with('-') => return Err(format!("unknown {cmd} flag '{other}'")),
            p if trace.is_some() => return Err(format!("unexpected {cmd} argument '{p}'")),
            p => (trace, i) = (Some(p.to_string()), i + 1),
        }
    }
    Ok((
        trace.ok_or_else(|| format!("{cmd} requires <trace.json>"))?,
        val.ok_or_else(|| format!("{cmd} requires {flag} <X>"))?,
        json,
    ))
}

pub(crate) fn parse_out_flag(
    slot: &mut Option<String>,
    args: &[String],
    i: &mut usize,
) -> Result<(), String> {
    if slot.is_some() {
        return Err("duplicate flag '--out'".into());
    }
    let p = args.get(*i + 1).ok_or("--out requires a file path")?;
    if p.is_empty() || p.starts_with('-') {
        return Err(format!("invalid --out path '{p}'"));
    }
    *slot = Some(p.clone());
    *i += 2;
    Ok(())
}

pub(crate) fn parse_trace_out_impl(
    args: &[String],
    cmd: &str,
    allow_json: bool,
) -> Result<(String, Option<String>, bool), String> {
    let (mut trace, mut out, mut json, mut i) = (None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--out" => parse_out_flag(&mut out, args, &mut i)?,
            "--json" if allow_json && json => return Err("duplicate flag '--json'".into()),
            "--json" if allow_json => (json, i) = (true, i + 1),
            f if f.starts_with('-') => return Err(format!("unknown {cmd} flag '{f}'")),
            p if trace.is_some() => return Err(format!("unexpected {cmd} argument '{p}'")),
            p => (trace, i) = (Some(p.to_string()), i + 1),
        }
    }
    Ok((
        trace.ok_or_else(|| format!("{cmd} requires <trace.json>"))?,
        out,
        json,
    ))
}

pub(crate) fn parse_trace_out_args(
    args: &[String],
    cmd: &str,
) -> Result<(String, Option<String>), String> {
    let (trace, out, _) = parse_trace_out_impl(args, cmd, false)?;
    Ok((trace, out))
}

pub(crate) fn parse_trace_flag_args<F>(
    args: &[String],
    cmd: &str,
    mut on_flag: F,
) -> Result<(String, bool), String>
where
    F: FnMut(&[String], &mut usize) -> Result<bool, String>,
{
    let (mut trace, mut json, mut i) = (None, false, 0);
    while i < args.len() {
        if on_flag(args, &mut i)? {
            continue;
        }
        match args[i].as_str() {
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            f if f.starts_with('-') => return Err(format!("unknown {cmd} flag '{f}'")),
            p if trace.is_some() => return Err(format!("unexpected {cmd} argument '{p}'")),
            p => (trace, i) = (Some(p.to_string()), i + 1),
        }
    }
    Ok((
        trace.ok_or_else(|| format!("{cmd} requires <trace.json>"))?,
        json,
    ))
}

pub(crate) fn parse_two_trace_args<F>(
    args: &[String],
    cmd: &str,
    mut on_flag: F,
) -> Result<(String, String, bool), String>
where
    F: FnMut(&[String], &mut usize) -> Result<bool, String>,
{
    let (mut files, mut json, mut i) = (Vec::new(), false, 0);
    while i < args.len() {
        if on_flag(args, &mut i)? {
            continue;
        }
        match args[i].as_str() {
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => (json, i) = (true, i + 1),
            f if f.starts_with('-') => return Err(format!("unknown {cmd} flag '{f}'")),
            p => {
                files.push(p.to_string());
                i += 1;
            }
        }
    }
    if files.len() < 2 {
        return Err(format!("{cmd} requires <baseline.json> <candidate.json>"));
    }
    if files.len() > 2 {
        return Err(format!("unexpected {cmd} argument '{}'", files[2]));
    }
    Ok((files.remove(0), files.remove(0), json))
}
