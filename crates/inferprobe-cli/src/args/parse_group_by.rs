//! CLI argument parser for group-by subcommand.

use inferprobe_core::GroupSortBy;

/// Parsed arguments for `inferprobe group-by`.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupByArgs {
    pub trace_file: String,
    pub sort_by: GroupSortBy,
    pub limit: usize,
    pub json: bool,
}

fn parse_sort_flag(args: &[String], i: &mut usize) -> Result<GroupSortBy, String> {
    let raw = args.get(*i + 1).ok_or("--sort-by requires a value")?;
    let val = GroupSortBy::parse(raw)?;
    *i += 2;
    Ok(val)
}

/// Parses `inferprobe group-by <trace.json> [--sort-by total|count|avg|max] [--limit N] [--json]`.
pub fn parse_group_by(args: &[String]) -> Result<GroupByArgs, String> {
    let (mut trace_file, mut sort_by, mut limit, mut json, mut i) = (None, None, None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--sort-by" if sort_by.is_some() => return Err("duplicate flag '--sort-by'".into()),
            "--sort-by" => sort_by = Some(parse_sort_flag(args, &mut i)?),
            "--limit" if limit.is_some() => return Err("duplicate flag '--limit'".into()),
            "--limit" => limit = Some(super::parse_limit(args, &mut i)?),
            "--json" if json => return Err("duplicate flag '--json'".into()),
            "--json" => {
                json = true;
                i += 1;
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown group-by flag '{other}'"));
            }
            path if trace_file.is_some() => {
                return Err(format!("unexpected group-by argument '{path}'"));
            }
            path => {
                trace_file = Some(path.to_string());
                i += 1;
            }
        }
    }
    let trace_file = trace_file.ok_or("group-by requires <trace.json>")?;
    Ok(GroupByArgs {
        trace_file,
        sort_by: sort_by.unwrap_or(GroupSortBy::Total),
        limit: limit.unwrap_or(10),
        json,
    })
}
