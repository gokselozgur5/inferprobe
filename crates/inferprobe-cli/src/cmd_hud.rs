//! Live system and process telemetry HUD command runner.

use std::{io::IsTerminal, process, thread, time::Duration};

use inferprobe_core::LiveTelemetrySampler;

use crate::hud_live::format_live_hud;

/// Executes `inferprobe hud` for `ticks` cycles (or continuously if `None`).
pub fn exec_hud(ticks: Option<usize>, interval_ms: u64, pid: Option<u32>, json: bool) {
    let mut sampler = LiveTelemetrySampler::new(pid.unwrap_or_else(process::id));
    let (mut cpu_hist, mut rss_hist) = (Vec::new(), Vec::new());
    let is_tty = std::io::stdout().is_terminal();
    let mut tick = 0usize;
    loop {
        let snap = sampler.sample_tick(tick).unwrap_or_else(|e| {
            eprintln!("Error: {}", e);
            process::exit(1);
        });
        cpu_hist.push(snap.system.cpu_util_pct);
        rss_hist.push(snap.process.rss_kb as f64);
        if json {
            println!("{}", snap.to_json());
        } else {
            if is_tty && tick > 0 {
                print!("\x1b[2J\x1b[H");
            }
            print!("{}", format_live_hud(&snap, ticks, &cpu_hist, &rss_hist));
        }
        tick += 1;
        if ticks.is_some_and(|max| tick >= max) {
            break;
        }
        if interval_ms > 0 {
            thread::sleep(Duration::from_millis(interval_ms));
        }
    }
}
