use xtop_addon_api::model::ProcessDetails;
use xtop_layer_api::LayerState;

use super::super::processes::ProcessRow;
use crate::app::{NetLayer, Sort};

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

#[allow(clippy::too_many_arguments)]
pub(super) fn row(
    pid: u32,
    name: String,
    user: String,
    cmd: String,
    rx: u64,
    tx: u64,
    rx_rate: f64,
    tx_rate: f64,
) -> ProcessRow {
    ProcessRow {
        pid,
        name,
        user,
        cmd,
        rx,
        tx,
        total: rx.saturating_add(tx),
        rx_rate,
        tx_rate,
        rate: rx_rate + tx_rate,
        share: 0.0,
    }
}

pub(super) fn set_shares(rows: &mut [ProcessRow]) {
    let total: u64 = rows.iter().map(|row| row.total).sum();
    for row in rows {
        row.share = if total == 0 {
            0.0
        } else {
            row.total as f64 * 100.0 / total as f64
        };
    }
}

pub(super) fn sort_rows(rows: &mut [ProcessRow], sort: Sort) {
    rows.sort_by(|a, b| match sort {
        Sort::Total => b.total.cmp(&a.total),
        Sort::Rx => b.rx.cmp(&a.rx),
        Sort::Tx => b.tx.cmp(&a.tx),
        Sort::Rate => b.rate.total_cmp(&a.rate).then(b.total.cmp(&a.total)),
    });
}

pub(super) fn finish_selection(
    layer: &mut NetLayer,
    rows: Vec<ProcessRow>,
    state: &LayerState,
) -> (Vec<ProcessRow>, Option<usize>) {
    layer.last_pids = rows.iter().map(|row| row.pid).collect();
    if let Some(selection) = state
        .selection
        .as_deref()
        .and_then(|value| value.parse::<u32>().ok())
    {
        if let Some(index) = layer.last_pids.iter().position(|pid| *pid == selection) {
            layer.selected = index;
        }
    }
    if layer.last_pids.is_empty() {
        layer.selected = 0;
        (rows, None)
    } else {
        layer.selected = layer.selected.min(layer.last_pids.len() - 1);
        let selected = Some(layer.selected);
        (rows, selected)
    }
}
