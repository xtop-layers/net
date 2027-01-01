use xtop_addon_api::model::{ProcessDetails, ProcessInfo};

use crate::app::NetLayer;

pub(super) fn rates(
    layer: &NetLayer,
    detail: &ProcessDetails,
    rx: u64,
    tx: u64,
    elapsed: f64,
) -> (f64, f64) {
    let Some((prev_rx, prev_tx)) = layer.proc_prev.get(&detail.pid).copied() else {
        return (0.0, 0.0);
    };
    (
        rx.saturating_sub(prev_rx) as f64 / elapsed,
        tx.saturating_sub(prev_tx) as f64 / elapsed,
    )
}

pub(super) fn command(process: &ProcessInfo) -> String {
    if !process.cmd_full.is_empty() {
        process.cmd_full.join(" ")
    } else if !process.cmd.is_empty() {
        process.cmd.clone()
    } else {
        process.name.clone()
    }
}
