//! Deterministic Edge AI, GPU & Pipeline Profiler Core.
//!
//! Provides zero-dependency latency percentiles, structured tracing,
//! Chrome Trace export, telemetry sampling, and regression gating.

pub mod budget;
pub mod cardinality;
pub mod check_count;
pub mod check_diff;
pub mod check_gap;
pub mod check_memory;
pub mod check_names;
pub mod check_order;
pub mod check_total;
pub mod check_trace;
pub mod compare;
pub mod concurrency_peak;
pub mod diff_traces;
pub mod doctor;
pub mod export_csv;
pub mod filter_trace;
pub mod flame_fold;
pub mod flamegraph;
pub mod gate;
pub mod group_by;
pub mod histogram;
pub mod hw;
pub mod idle_gaps;
pub mod merge_traces;
pub mod ndjson;
pub mod rename_spans;
pub mod sample;
pub mod slice_trace;
pub mod sort_trace;
pub mod span_histogram;
pub mod stats;
pub mod subproc;
pub mod summary;
pub mod sys_telemetry;
pub mod tail_latency;
pub mod telemetry;
pub mod throughput;
pub mod timeline;
pub mod top;
pub mod trace;
pub mod validate;

pub use budget::{evaluate_budget, BudgetCheck, BudgetPolicy, BudgetReport};
pub use cardinality::{analyze_cardinality, CardinalityNameCount, CardinalityReport};
pub use check_count::{check_span_count, CheckCountReport};
pub use check_diff::{check_diff_regressions, CheckDiffReport, SpanRegression};
pub use check_gap::{check_max_idle_gap, CheckGapReport};
pub use check_memory::{analyze_memory_growth, MemoryCheckReport};
pub use check_names::{check_forbidden_names, CheckNamesReport, NameViolation};
pub use check_order::{check_monotonic_order, CheckOrderReport, OrderViolation};
pub use check_total::{check_total_duration, CheckTotalReport};
pub use check_trace::{check_trace_outliers, SpanViolation, TraceCheckReport};
pub use compare::{
    compare_reports, parse_bench_report, BenchReportMetrics, ComparePolicy, CompareReport,
};
pub use concurrency_peak::{analyze_concurrency_peak, ConcurrencyPeakReport};
pub use diff_traces::{diff_traces, SpanDiffEntry, TraceDiffReport};
pub use doctor::{
    collect_doctor_report, evaluate_doctor_checks, evaluate_gpu_check, CheckStatus, DoctorCheck,
    DoctorReport, GpuToolProbe,
};
pub use export_csv::spans_to_csv;
pub use filter_trace::{
    filter_traces, format_filtered_spans_json, FilterPolicy, FilterTraceReport,
};
pub use flame_fold::spans_to_folded;
pub use flamegraph::{escape_html, render_html_report};
pub use gate::{evaluate_regression, RegressionPolicy, RegressionReport};
pub use group_by::{group_spans, GroupByReport, GroupSortBy, SpanGroupEntry};
pub use histogram::{LatencyHistogram, LatencySummary};
pub use hw::{collect_host_hardware, parse_nvidia_smi_csv, HardwareSnapshot};
pub use idle_gaps::{find_idle_gaps, IdleGap, IdleGapsReport};
pub use merge_traces::{
    format_merged_spans_json, merge_traces, summarize_merged_traces, MergeTraceReport,
};
pub use ndjson::{parse_ndjson_spans, parse_span_line, parse_trace_json_or_ndjson};
pub use rename_spans::{format_renamed_spans_json, rename_span_prefixes, RenameSpansReport};
pub use sample::{format_sampled_spans_json, sample_spans, SampleReport};
pub use slice_trace::{format_sliced_spans_json, slice_trace, SlicePolicy, SliceTraceReport};
pub use sort_trace::{format_sorted_spans_json, sort_spans, SortTraceReport};
pub use span_histogram::{span_histogram, SpanHistogramReport};
pub use stats::{
    build_histogram_buckets, build_histogram_buckets_with_bins, compute_latency_stats,
    format_ascii_histogram, parse_latency_samples, HistogramBucket, LatencyStats,
};
pub use subproc::run_subprocess_benchmark;
pub use summary::{summarize_trace, TraceSummaryReport};
pub use sys_telemetry::{LiveSnapshot, LiveTelemetrySampler, ProcessDetail, SystemTelemetry};
pub use tail_latency::{tail_latency_by_name, SpanTailEntry, TailLatencyReport};
pub use telemetry::{run_synthetic_pipeline, PipelineStageSpec, ProcessTelemetry};
pub use throughput::{analyze_throughput, ThroughputReport};
pub use timeline::{analyze_timeline, TimelineReport};
pub use top::{top_spans, TopSpanEntry, TopSpansReport};
pub use trace::{Span, TraceSession};
pub use validate::{validate_trace, ValidateReport};

/// Returns the inferprobe core version string.
pub fn version() -> &'static str {
    "0.1.0"
}
