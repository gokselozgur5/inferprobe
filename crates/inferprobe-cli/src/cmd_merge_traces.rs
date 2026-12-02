//! Multi-trace merger subcommand execution.

use std::fs;
use std::process;

use inferprobe_core::{
    format_merged_spans_json, merge_traces, parse_trace_json_or_ndjson, summarize_merged_traces,
    Span,
};

use crate::args::parse_merge_traces::MergeTracesArgs;

fn fail(msg: String) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1);
}

/// Loads input traces, merges deterministically, and writes JSON array or prints summary.
pub fn exec_merge_traces(opts: &MergeTracesArgs) {
    let mut traces: Vec<Vec<Span>> = Vec::with_capacity(opts.input_files.len());
    for path in &opts.input_files {
        let raw = fs::read_to_string(path)
            .unwrap_or_else(|e| fail(format!("failed to read '{path}': {e}")));
        let session = parse_trace_json_or_ndjson(&raw)
            .unwrap_or_else(|e| fail(format!("invalid trace '{path}': {e}")));
        traces.push(session.spans().to_vec());
    }
    let merged = merge_traces(&traces).unwrap_or_else(|e| fail(format!("merge-traces error: {e}")));
    let merged_json = format_merged_spans_json(&merged);
    if let Some(out_path) = &opts.out_file {
        fs::write(out_path, &merged_json)
            .unwrap_or_else(|e| fail(format!("failed to write '{out_path}': {e}")));
        let rep = summarize_merged_traces(traces.len(), &merged, Some(out_path));
        if opts.json {
            println!("{}", rep.to_json());
        } else {
            print!("{}", rep.to_text());
        }
    } else if opts.json {
        println!("{merged_json}");
    } else {
        print!(
            "{}",
            summarize_merged_traces(traces.len(), &merged, None).to_text()
        );
    }
}
