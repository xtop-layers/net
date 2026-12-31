//! Network process rows extracted from snapshot details.

use std::collections::HashMap;

use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::LayerState;

use super::config::Config;
use super::processes::ProcessRow;
use crate::app::{NetLayer, Sort};

pub(crate) fn rows(
    layer: &mut NetLayer,
    snapshot: &SystemSnapshot,
    state: &LayerState,
    cfg: &Config,
) -> (Vec<ProcessRow>, Option<usize>) {
    let names: HashMap<u32, &str> = snapshot
        .processes
        .iter()
        .map(|process| (process.pid, process.name.as_str()))
        .collect();
    let mut rows: Vec<ProcessRow> = snapshot
        .details
        .processes
        .iter()
        .filter_map(|detail| {
            let rx = detail.network_rx_bytes?;
            let tx = detail.network_tx_bytes?;
            if rx == 0 && tx == 0 {
                return None;
            }
            Some(ProcessRow {
                pid: detail.pid,
                name: names.get(&detail.pid).copied().unwrap_or("?").to_string(),
                rx,
                tx,
                total: rx.saturating_add(tx),
            })
        })
        .collect();
    rows.sort_by(|a, b| match layer.sort {
        Sort::Total => b.total.cmp(&a.total),
        Sort::Rx => b.rx.cmp(&a.rx),
        Sort::Tx => b.tx.cmp(&a.tx),
    });
    if rows.len() > cfg.processes {
        rows.truncate(cfg.processes);
    }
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
