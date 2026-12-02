# inferprobe

Deterministic Edge AI, GPU & Pipeline Profiler with Latency Percentiles, Memory Telemetry, Chrome Trace Export, and CI Regression Gates in pure Rust.

## Features

- **Zero External Dependencies**: Pure Rust `std` implementation for instant builds and auditable profiling binaries.
- **Deterministic Latency Percentiles**: High-resolution latency summary (`p50`, `p90`, `p95`, `p99`, `p999`, jitter, stddev, ops/sec).
- **Structured Tracing**: Pipeline stage spans with Chrome Trace Event format export (`chrome://tracing` or Perfetto).
- **CI Regression Gate**: Automated pass/fail policy evaluation comparing baseline and current run metrics.
- **Wave 2 Telemetry & Reporting**: Zero-dep NDJSON span ingestion, HTML/SVG flamegraphs & latency dashboards, host/GPU telemetry, and subprocess benchmarking.
- **CLI Suite**: Easy-to-use subcommands: `bench`, `cardinality`, `compare`, `concurrency-peak`, `diff-traces`, `export-csv`, `filter-trace`, `flame-fold`, `gaps`, `group-by`, `merge-traces`, `rename-spans`, `sample`, `slice-trace`, `sort-trace`, `span-histogram`, `budget`, `check-count`, `check-diff`, `check-gap`, `check-memory`, `check-names`, `check-order`, `check-total`, `check-trace`, `inspect`, `report`, `ingest`, `run`, `hw`, `doctor`, `stats`, `summary`, `tail-latency`, `throughput`, `timeline`, `top`, `validate`, and `hud`.

## Workspace Crates

- `crates/inferprobe-core`: Core statistical algorithms, trace structures, telemetry samplers, and regression policies.
- `crates/inferprobe-cli`: Command-line executable frontend.

## Quickstart

```bash
# Run benchmark and save summary and trace
cargo run -p inferprobe-cli -- bench --iterations 50 --out baseline.json --chrome-trace trace.json

# Ingest raw NDJSON spans into trace JSON
cargo run -p inferprobe-cli -- ingest spans.ndjson --out trace.json

# Generate self-contained HTML/SVG flamegraph report
cargo run -p inferprobe-cli -- report trace.json --out report.html

# Run subprocess benchmark repeatedly and capture trace + HTML dashboard
cargo run -p inferprobe-cli -- run --iterations 10 --out run_trace.json --html run_report.html -- echo "infer"

# Print host and GPU hardware snapshot
cargo run -p inferprobe-cli -- hw

# Inspect host CPU, memory, telemetry, and GPU tool readiness
cargo run -p inferprobe-cli -- doctor --json

# Compute latency percentiles and ASCII histogram from raw sample JSON
cargo run -p inferprobe-cli -- stats samples.json --json

# Print unified trace overview (span counts, percentiles, peak RSS, slowest span)
cargo run -p inferprobe-cli -- summary trace.json --json

# Rank slowest individual spans in a trace or NDJSON file
cargo run -p inferprobe-cli -- top trace.json --limit 5 --json

# Aggregate per-name span statistics sorted by total, count, avg, or max
cargo run -p inferprobe-cli -- group-by trace.json --sort-by total --limit 10 --json

# Compute per-span-name p50, p95, p99, and max latency percentiles
cargo run -p inferprobe-cli -- tail-latency trace.json --limit 10 --json

# Diff per-span total durations between baseline and candidate traces
cargo run -p inferprobe-cli -- diff-traces baseline_trace.json candidate_trace.json --limit 10 --json

# Gate matching span regressions between baseline and candidate traces
cargo run -p inferprobe-cli -- check-diff baseline_trace.json candidate_trace.json --max-regression-pct 10.0 --json

# Filter trace spans by minimum duration and name substring into a JSON file
cargo run -p inferprobe-cli -- filter-trace trace.json --min-ms 2.0 --name-contains infer --out filtered.json --json

# Slice trace spans whose start_us falls within a microsecond window into a JSON file
cargo run -p inferprobe-cli -- slice-trace trace.json --start-us 1000 --end-us 5000 --out sliced.json --json

# Merge two or more trace/NDJSON files deterministically into a single JSON array
cargo run -p inferprobe-cli -- merge-traces trace1.json trace2.ndjson --out merged.json --json

# Rewrite matching span name prefixes across a trace or NDJSON file
cargo run -p inferprobe-cli -- rename-spans trace.json --from v1_ --to v2_ --out renamed.json --json

# Deterministically downsample a trace or NDJSON file by keeping every Nth span
cargo run -p inferprobe-cli -- sample trace.json --every 5 --out sampled.json --json

# Export trace spans as RFC 4180 CSV to stdout or a file
cargo run -p inferprobe-cli -- export-csv trace.json --out trace.csv

# Export trace spans as folded flamegraph stacks in microseconds to stdout or a file
cargo run -p inferprobe-cli -- flame-fold trace.json --out stacks.folded

# Stream live host system and process telemetry HUD
cargo run -p inferprobe-cli -- hud --ticks 5 --interval-ms 500

# Inspect trace or metrics
cargo run -p inferprobe-cli -- inspect baseline.json

# Run command benchmark and capture JSON metrics
cargo run -p inferprobe-cli -- bench --runs 5 --json -- echo "infer" > baseline.json

# Evaluate p50/p95/p99 regression between baseline and candidate reports
cargo run -p inferprobe-cli -- compare baseline.json candidate.json --max-regression-pct 10.0 --json

# Gate a single report against absolute p50/p95/p99 latency and peak RSS limits
cargo run -p inferprobe-cli -- budget baseline.json --max-p99-ms 10.0 --max-rss-mb 256 --json

# Gate individual trace spans against per-span latency and peak RSS limits
cargo run -p inferprobe-cli -- check-trace trace.json --max-span-ms 5.0 --max-rss-mb 64 --json

# Gate cumulative total trace duration against a maximum millisecond ceiling
cargo run -p inferprobe-cli -- check-total trace.json --max-total-ms 10.0 --json

# Gate total trace span count within optional minimum and maximum bounds
cargo run -p inferprobe-cli -- check-count trace.json --min 1 --max 500 --json

# Gate trace peak RSS and retained memory growth for leak detection
cargo run -p inferprobe-cli -- check-memory trace.json --max-rss-mb 64 --max-growth-mb 8 --json

# Validate trace JSON or NDJSON schema, span names, and durations
cargo run -p inferprobe-cli -- validate trace.json --json

# Analyze trace wall-clock window, total span time, and concurrency factor
cargo run -p inferprobe-cli -- timeline trace.json --json

# Compute sweep-line peak simultaneous active spans and optionally gate concurrency spikes
cargo run -p inferprobe-cli -- concurrency-peak trace.json --max-concurrent 4 --json

# Detect and rank idle gaps between merged active span intervals
cargo run -p inferprobe-cli -- gaps trace.json --min-gap-ms 1.0 --limit 10 --json

# Gate merged idle stalls between active spans against a maximum millisecond ceiling
cargo run -p inferprobe-cli -- check-gap trace.json --max-gap-ms 5.0 --json

# Measure trace ops/sec throughput and optionally gate against a minimum floor
cargo run -p inferprobe-cli -- throughput trace.json --min-ops-sec 500 --json

# Count unique span names, rank top occurrences, and optionally gate high cardinality
cargo run -p inferprobe-cli -- cardinality trace.json --max-unique 32 --limit 10 --json

# Gate trace span names against forbidden debug or fallback patterns
cargo run -p inferprobe-cli -- check-names trace.json --forbid debug --forbid fallback --json

# Gate trace spans for monotonically non-decreasing start_us timestamps
cargo run -p inferprobe-cli -- check-order trace.json --json

# Deterministically sort trace spans by (start_us, duration_us, name) into a JSON file
cargo run -p inferprobe-cli -- sort-trace trace.json --out sorted.json --json

# Compute latency percentiles and ASCII histogram for one span name in a trace
cargo run -p inferprobe-cli -- span-histogram trace.json --name forward --bins 10 --json
```

## Verification

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
```
