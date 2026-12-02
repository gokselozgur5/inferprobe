//! ANSI live system and process telemetry HUD formatter.

use inferprobe_core::LiveSnapshot;

use crate::hud::{generate_jitter_bar, generate_sparkline};

fn gpu_line(snap: &LiveSnapshot) -> String {
    let hw = &snap.hardware;
    let Some(ref name) = hw.gpu_name else {
        return "N/A (CPU-only)".into();
    };
    let util = hw.gpu_util_pct.map_or("?".into(), |u| format!("{:.0}%", u));
    match (hw.vram_used_mb, hw.vram_total_mb) {
        (Some(u), Some(t)) => format!("{} ({} | {}/{}MB)", name, util, u, t),
        _ => format!("{} ({})", name, util),
    }
}

pub(crate) fn hud_rule() -> String {
    let (c_dim, c_rst) = if std::env::var("NO_COLOR").is_err() {
        ("\x1b[38;5;244m", "\x1b[0m")
    } else {
        ("", "")
    };
    format!("{}+{}+{}\n", c_dim, "-".repeat(72), c_rst)
}

/// Formats the header, host hardware, and GPU telemetry block.
pub fn format_live_header(snap: &LiveSnapshot, ticks: Option<usize>) -> String {
    let (s, hw) = (&snap.system, &snap.hardware);
    let t = ticks.map_or_else(
        || (snap.tick + 1).to_string(),
        |n| format!("{}/{}", snap.tick + 1, n),
    );
    let rule = hud_rule();
    format!(
        "{}|  INFERPROBE // LIVE SYSTEM & PROCESS HUD (tick {})\n{}|  Host: {} | {} ({}c) | {}ms\n|  GPU:  {}\n{}",
        rule, t, rule, hw.platform, hw.cpu_model, s.cpu_cores, snap.elapsed_ms, gpu_line(snap), rule
    )
}

/// Formats a complete live HUD frame including CPU/MEM bars and sparklines.
pub fn format_live_hud(
    snap: &LiveSnapshot,
    ticks: Option<usize>,
    cpu_hist: &[f64],
    rss_hist: &[f64],
) -> String {
    let (s, p) = (&snap.system, &snap.process);
    let mem_pct = if s.mem_total_mb > 0 {
        (s.mem_used_mb as f64 / s.mem_total_mb as f64) * 100.0
    } else {
        0.0
    };
    let (c_cyan, c_rst) = if std::env::var("NO_COLOR").is_err() {
        ("\x1b[38;5;39m", "\x1b[0m")
    } else {
        ("", "")
    };
    let cpu_bar = generate_jitter_bar(s.cpu_util_pct, 100.0, 16);
    let mem_bar = generate_jitter_bar(mem_pct, 100.0, 16);
    let cpu_sp = generate_sparkline(cpu_hist, 16);
    let rss_sp = generate_sparkline(rss_hist, 16);
    let th = p.threads.map_or("N/A".into(), |t| t.to_string());
    format!(
        "{}|  CPU: {:>5.1}% {}[{}]{} [{}] load={:.2}\n|  MEM: {:>5.1}% [{}] {}/{} MB\n|  PID: {} ({}) | RSS: {}KB [{}] | CPU: {:.1}% | Thr: {}\n{}",
        format_live_header(snap, ticks),
        s.cpu_util_pct, c_cyan, cpu_bar, c_rst, cpu_sp, s.load_avg_1m,
        mem_pct, mem_bar, s.mem_used_mb, s.mem_total_mb,
        p.pid, p.name, p.rss_kb, rss_sp, p.cpu_pct, th,
        hud_rule()
    )
}
