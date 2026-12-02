//! Live host system and process telemetry collection.

pub mod linux_collect;
pub mod linux_proc;
pub mod linux_proc_pid;
pub mod macos_collect;
pub mod macos_sys;
pub mod model;
pub mod proc_collect;
pub mod ps_parser;
pub mod sampler;
pub mod sys_collect;
#[cfg(test)]
mod tests;

pub use model::{LiveSnapshot, ProcessDetail, SystemTelemetry};
pub use sampler::LiveTelemetrySampler;
