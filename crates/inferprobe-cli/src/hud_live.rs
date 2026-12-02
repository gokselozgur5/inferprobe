//! ANSI live system and process telemetry HUD formatter.

use inferprobe_core::LiveSnapshot;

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
