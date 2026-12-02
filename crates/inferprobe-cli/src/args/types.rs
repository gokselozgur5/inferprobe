//! CLI command enumeration definitions.

use super::parse_budget::BudgetArgs;
use super::parse_cardinality::CardinalityArgs;
use super::parse_check_count::CheckCountArgs;
use super::parse_check_diff::CheckDiffArgs;
use super::parse_check_gap::CheckGapArgs;
use super::parse_check_memory::CheckMemoryArgs;
use super::parse_check_names::CheckNamesArgs;
use super::parse_check_order::CheckOrderArgs;
use super::parse_check_total::CheckTotalArgs;
use super::parse_check_trace::CheckTraceArgs;
use super::parse_compare::CompareArgs;
use super::parse_concurrency_peak::ConcurrencyPeakArgs;
use super::parse_diff_traces::DiffTracesArgs;
use super::parse_export_csv::ExportCsvArgs;
use super::parse_filter_trace::FilterTraceArgs;
use super::parse_flame_fold::FlameFoldArgs;
use super::parse_gaps::GapsArgs;
use super::parse_group_by::GroupByArgs;
use super::parse_merge_traces::MergeTracesArgs;
use super::parse_rename_spans::RenameSpansArgs;
use super::parse_sample::SampleArgs;
use super::parse_slice_trace::SliceTraceArgs;
use super::parse_sort_trace::SortTraceArgs;
use super::parse_span_histogram::SpanHistogramArgs;
use super::parse_summary::SummaryArgs;
use super::parse_tail_latency::TailLatencyArgs;
use super::parse_throughput::ThroughputArgs;
use super::parse_timeline::TimelineArgs;
use super::parse_top::TopArgs;
use super::parse_validate::ValidateArgs;

#[derive(Debug, PartialEq)]
pub enum CliCommand {
    Bench {
        iterations: usize,
        out_file: Option<String>,
        chrome_trace_file: Option<String>,
    },
    BenchCmd {
        cmd: String,
        args: Vec<String>,
        runs: usize,
        max_p99_ms: Option<f64>,
        json: bool,
    },
    Budget(BudgetArgs),
    Cardinality(CardinalityArgs),
    CheckCount(CheckCountArgs),
    CheckDiff(CheckDiffArgs),
    CheckGap(CheckGapArgs),
    CheckMemory(CheckMemoryArgs),
    CheckNames(CheckNamesArgs),
    CheckOrder(CheckOrderArgs),
    CheckTotal(CheckTotalArgs),
    CheckTrace(CheckTraceArgs),
    Compare(CompareArgs),
    ConcurrencyPeak(ConcurrencyPeakArgs),
    DiffTraces(DiffTracesArgs),
    ExportCsv(ExportCsvArgs),
    FilterTrace(FilterTraceArgs),
    FlameFold(FlameFoldArgs),
    Gaps(GapsArgs),
    GroupBy(GroupByArgs),
    Inspect {
        file: String,
    },
    MergeTraces(MergeTracesArgs),
    RenameSpans(RenameSpansArgs),
    Sample(SampleArgs),
    Report {
        trace_file: String,
        out_file: String,
    },
    Ingest {
        ndjson_file: String,
        out_file: String,
    },
    Run {
        cmd: String,
        args: Vec<String>,
        iterations: usize,
        out_file: Option<String>,
        html_file: Option<String>,
    },
    Hw,
    Doctor {
        json: bool,
    },
    Stats {
        input_file: String,
        json: bool,
    },
    SliceTrace(SliceTraceArgs),
    SortTrace(SortTraceArgs),
    SpanHistogram(SpanHistogramArgs),
    Summary(SummaryArgs),
    TailLatency(TailLatencyArgs),
    Throughput(ThroughputArgs),
    Timeline(TimelineArgs),
    Top(TopArgs),
    Validate(ValidateArgs),
    Hud {
        ticks: Option<usize>,
        interval_ms: u64,
        pid: Option<u32>,
        json: bool,
    },
    Help,
}
