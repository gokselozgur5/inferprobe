mod args;
mod cmd_bench;
mod cmd_budget;
mod cmd_cardinality;
mod cmd_check_count;
mod cmd_check_diff;
mod cmd_check_gap;
mod cmd_check_memory;
mod cmd_check_names;
mod cmd_check_order;
mod cmd_check_total;
mod cmd_check_trace;
mod cmd_compare;
mod cmd_concurrency_peak;
mod cmd_diff_traces;
mod cmd_doctor;
mod cmd_export_csv;
mod cmd_filter_trace;
mod cmd_flame_fold;
mod cmd_gaps;
mod cmd_group_by;
mod cmd_hud;
mod cmd_hw;
mod cmd_ingest;
mod cmd_merge_traces;
mod cmd_rename_spans;
mod cmd_report;
mod cmd_run;
mod cmd_sample;
mod cmd_slice_trace;
mod cmd_sort_trace;
mod cmd_span_histogram;
mod cmd_stats;
mod cmd_summary;
mod cmd_tail_latency;
mod cmd_throughput;
mod cmd_timeline;
mod cmd_top;
mod cmd_validate;
mod hud;
mod hud_live;

use std::env;
use std::fs;
use std::process;

use args::{parse_cli_args, CliCommand};
use cmd_bench::exec_bench_cmd;
use cmd_budget::exec_budget;
use cmd_cardinality::exec_cardinality;
use cmd_check_count::exec_check_count;
use cmd_check_diff::exec_check_diff;
use cmd_check_gap::exec_check_gap;
use cmd_check_memory::exec_check_memory;
use cmd_check_names::exec_check_names;
use cmd_check_order::exec_check_order;
use cmd_check_total::exec_check_total;
use cmd_check_trace::exec_check_trace;
use cmd_compare::{exec_compare_with_policy, parse_key};
use cmd_concurrency_peak::exec_concurrency_peak;
use cmd_diff_traces::exec_diff_traces;
use cmd_doctor::exec_doctor;
use cmd_export_csv::exec_export_csv;
use cmd_filter_trace::exec_filter_trace;
use cmd_flame_fold::exec_flame_fold;
use cmd_gaps::exec_gaps;
use cmd_group_by::exec_group_by;
use cmd_hud::exec_hud;
use cmd_hw::exec_hw;
use cmd_ingest::exec_ingest;
use cmd_merge_traces::exec_merge_traces;
use cmd_rename_spans::exec_rename_spans;
use cmd_report::exec_report;
use cmd_run::exec_run;
use cmd_sample::exec_sample;
use cmd_slice_trace::exec_slice_trace;
use cmd_sort_trace::exec_sort_trace;
use cmd_span_histogram::exec_span_histogram;
use cmd_stats::exec_stats;
use cmd_summary::exec_summary;
use cmd_tail_latency::exec_tail_latency;
use cmd_throughput::exec_throughput;
use cmd_timeline::exec_timeline;
use cmd_top::exec_top;
use cmd_validate::exec_validate;
use hud::print_bench_hud;
use inferprobe_core::{run_synthetic_pipeline, PipelineStageSpec};

fn main() {
    let raw_args: Vec<String> = env::args().collect();
    match parse_cli_args(&raw_args) {
        Ok(CliCommand::Bench {
            iterations,
            out_file,
            chrome_trace_file,
        }) => {
            exec_bench(iterations, out_file, chrome_trace_file);
        }
        Ok(CliCommand::BenchCmd {
            cmd,
            args,
            runs,
            max_p99_ms,
            json,
        }) => {
            exec_bench_cmd(&cmd, &args, runs, max_p99_ms, json);
        }
        Ok(CliCommand::Budget(opts)) => exec_budget(&opts),
        Ok(CliCommand::Cardinality(opts)) => exec_cardinality(&opts),
        Ok(CliCommand::CheckCount(opts)) => exec_check_count(&opts),
        Ok(CliCommand::CheckDiff(opts)) => exec_check_diff(&opts),
        Ok(CliCommand::CheckGap(opts)) => exec_check_gap(&opts),
        Ok(CliCommand::CheckMemory(opts)) => exec_check_memory(&opts),
        Ok(CliCommand::CheckNames(opts)) => exec_check_names(&opts),
        Ok(CliCommand::CheckOrder(opts)) => exec_check_order(&opts),
        Ok(CliCommand::CheckTotal(opts)) => exec_check_total(&opts),
        Ok(CliCommand::CheckTrace(opts)) => exec_check_trace(&opts),
        Ok(CliCommand::Compare(opts)) => {
            exec_compare_with_policy(
                &opts.baseline_file,
                &opts.candidate_file,
                &opts.policy(),
                opts.json,
            );
        }
        Ok(CliCommand::ConcurrencyPeak(opts)) => exec_concurrency_peak(&opts),
        Ok(CliCommand::DiffTraces(opts)) => exec_diff_traces(&opts),
        Ok(CliCommand::ExportCsv(opts)) => exec_export_csv(&opts),
        Ok(CliCommand::FilterTrace(opts)) => exec_filter_trace(&opts),
        Ok(CliCommand::FlameFold(opts)) => exec_flame_fold(&opts),
        Ok(CliCommand::Gaps(opts)) => exec_gaps(&opts),
        Ok(CliCommand::GroupBy(opts)) => exec_group_by(&opts),
        Ok(CliCommand::Inspect { file }) => exec_inspect(&file),
        Ok(CliCommand::MergeTraces(opts)) => exec_merge_traces(&opts),
        Ok(CliCommand::RenameSpans(opts)) => exec_rename_spans(&opts),
        Ok(CliCommand::Sample(opts)) => exec_sample(&opts),
        Ok(CliCommand::Report {
            trace_file,
            out_file,
        }) => exec_report(&trace_file, &out_file),
        Ok(CliCommand::Ingest {
            ndjson_file,
            out_file,
        }) => exec_ingest(&ndjson_file, &out_file),
        Ok(CliCommand::Run {
            cmd,
            args,
            iterations,
            out_file,
            html_file,
        }) => exec_run(&cmd, &args, iterations, out_file, html_file),
        Ok(CliCommand::Hw) => exec_hw(),
        Ok(CliCommand::Doctor { json }) => exec_doctor(json),
        Ok(CliCommand::Stats { input_file, json }) => exec_stats(&input_file, json),
        Ok(CliCommand::SliceTrace(opts)) => exec_slice_trace(&opts),
        Ok(CliCommand::SortTrace(opts)) => exec_sort_trace(&opts),
        Ok(CliCommand::SpanHistogram(opts)) => exec_span_histogram(&opts),
        Ok(CliCommand::Summary(opts)) => exec_summary(&opts),
        Ok(CliCommand::TailLatency(opts)) => exec_tail_latency(&opts),
        Ok(CliCommand::Throughput(opts)) => exec_throughput(&opts),
        Ok(CliCommand::Timeline(opts)) => exec_timeline(&opts),
        Ok(CliCommand::Top(opts)) => exec_top(&opts),
        Ok(CliCommand::Validate(opts)) => exec_validate(&opts),
        Ok(CliCommand::Hud {
            ticks,
            interval_ms,
            pid,
            json,
        }) => exec_hud(ticks, interval_ms, pid, json),
        Ok(CliCommand::Help) => print_usage(),
        Err(err) => {
            eprintln!("Error: {}", err);
            print_usage();
            process::exit(1);
        }
    }
}

fn print_usage() {
    println!("inferprobe - Edge AI, GPU & Pipeline Profiler");
    println!("Usage:");
    println!("  inferprobe bench [--iterations N] [--out FILE] [--chrome-trace FILE]");
    println!("  inferprobe bench --runs <N> [--max-p99-ms <MS>] [--json] -- <cmd...>");
    println!(
        "  inferprobe budget <report.json> [--max-p50-ms X] [--max-p95-ms Y] [--max-p99-ms Z] [--max-rss-mb M] [--json]"
    );
    println!("  inferprobe cardinality <trace.json> [--max-unique N] [--limit M] [--json]");
    println!("  inferprobe check-count <trace.json> [--min N] [--max M] [--json]");
    println!(
        "  inferprobe check-diff <baseline.json> <candidate.json> [--max-regression-pct P] [--json]"
    );
    println!("  inferprobe check-gap <trace.json> --max-gap-ms X [--json]");
    println!(
        "  inferprobe check-memory <trace.json> [--max-rss-mb M] [--max-growth-mb G] [--json]"
    );
    println!(
        "  inferprobe check-names <trace.json> --forbid <pattern> [--forbid <pattern>...] [--json]"
    );
    println!("  inferprobe check-order <trace.json> [--json]");
    println!("  inferprobe check-total <trace.json> --max-total-ms X [--json]");
    println!("  inferprobe check-trace <trace.json> [--max-span-ms X] [--max-rss-mb M] [--json]");
    println!(
        "  inferprobe compare <baseline.json> <candidate.json> [--max-regression-pct P] [--json]"
    );
    println!("  inferprobe concurrency-peak <trace.json> [--max-concurrent N] [--json]");
    println!("  inferprobe diff-traces <baseline.json> <candidate.json> [--limit N] [--json]");
    println!("  inferprobe export-csv <trace.json> [--out <path.csv>]");
    println!(
        "  inferprobe filter-trace <trace.json> [--min-ms X] [--name-contains S] [--out <path>] [--json]"
    );
    println!("  inferprobe flame-fold <trace.json> [--out <path.folded>]");
    println!("  inferprobe gaps <trace.json> [--min-gap-ms X] [--limit N] [--json]");
    println!(
        "  inferprobe group-by <trace.json> [--sort-by total|count|avg|max] [--limit N] [--json]"
    );
    println!("  inferprobe inspect <trace.json>");
    println!(
        "  inferprobe merge-traces <input1.json> <input2.json> [more...] [--out <path>] [--json]"
    );
    println!(
        "  inferprobe rename-spans <trace.json> --from <prefix> --to <new> [--out <path>] [--json]"
    );
    println!("  inferprobe sample <trace.json> --every N [--out <path>] [--json]");
    println!("  inferprobe report <trace.json> --out <report.html>");
    println!("  inferprobe ingest <spans.ndjson> --out <trace.json>");
    println!("  inferprobe run [--iterations N] [--out FILE] [--html FILE] -- <cmd> [args...]");
    println!("  inferprobe hw");
    println!("  inferprobe doctor [--json]");
    println!("  inferprobe stats <input.json> [--json]");
    println!(
        "  inferprobe slice-trace <trace.json> [--start-us S] [--end-us E] [--out <path>] [--json]"
    );
    println!("  inferprobe sort-trace <trace.json> [--out <path>] [--json]");
    println!("  inferprobe span-histogram <trace.json> --name <span_name> [--bins N] [--json]");
    println!("  inferprobe summary <trace.json> [--json]");
    println!("  inferprobe tail-latency <trace.json> [--limit N] [--json]");
    println!("  inferprobe throughput <trace.json> [--min-ops-sec X] [--json]");
    println!("  inferprobe timeline <trace.json> [--json]");
    println!("  inferprobe top <trace.json> [--limit N] [--json]");
    println!("  inferprobe validate <trace.json> [--json]");
    println!("  inferprobe hud [--ticks N] [--interval-ms MS] [--pid PID] [--json]");
}

fn exec_bench(iterations: usize, out: Option<String>, chrome: Option<String>) {
    if iterations == 0 {
        eprintln!("Error: iterations must be >= 1");
        process::exit(1);
    }
    let stages = vec![
        PipelineStageSpec::new("preprocess", 1_000, "cpu"),
        PipelineStageSpec::new("inference", 4_000, "gpu:0"),
        PipelineStageSpec::new("postprocess", 1_000, "cpu"),
    ];
    let (histogram, session) = run_synthetic_pipeline(&stages, iterations);
    let summary = histogram.summarize(None).unwrap_or_else(|| {
        eprintln!("Error: failed to generate latency summary");
        process::exit(1);
    });
    print_bench_hud(&summary, histogram.samples(), iterations);
    if let Some(path) = out {
        if let Err(e) = fs::write(&path, summary.to_json()) {
            eprintln!("Error: failed to write summary to '{}': {}", path, e);
            process::exit(1);
        }
        println!("Summary saved to {}", path);
    }
    if let Some(path) = chrome {
        if let Err(e) = fs::write(&path, session.to_chrome_trace()) {
            eprintln!("Error: failed to write chrome trace to '{}': {}", path, e);
            process::exit(1);
        }
        println!("Chrome trace saved to {}", path);
    }
}

fn exec_inspect(path: &str) {
    let content = fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("Error: failed to read file '{}': {}", path, e);
        process::exit(1);
    });
    println!("Inspect Summary for {}", path);
    if let (Some(p50), Some(p90), Some(p99)) = (
        parse_key(&content, "p50_us"),
        parse_key(&content, "p90_us"),
        parse_key(&content, "p99_us"),
    ) {
        println!(
            "  p50: {:.2} us | p90: {:.2} us | p99: {:.2} us",
            p50, p90, p99
        );
    } else {
        println!("  Trace file bytes: {}", content.len());
    }
}
