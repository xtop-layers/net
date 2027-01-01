//! Network process rows extracted from snapshot details with per-tick rates.

mod rows;

use std::collections::HashMap;

use xtop_addon_api::model::{ProcessInfo, SystemSnapshot};
use xtop_layer_api::LayerState;

use super::config::Config;
use super::processes::ProcessRow;
use crate::app::NetLayer;
use rows::{finish_selection, rates, row, set_shares, sort_rows};

pub(crate) fn rows(
    layer: &mut NetLayer,
    snapshot: &SystemSnapshot,
    state: &LayerState,
    cfg: &Config,
    unix_time: u64,
) -> (Vec<ProcessRow>, Option<usize>) {
    let processes: HashMap<u32, &ProcessInfo> = snapshot
        .processes
        .iter()
        .map(|process| (process.pid, process))
        .collect();
    let elapsed = layer
        .proc_prev_time
        .map(|previous| unix_time.saturating_sub(previous))
        .filter(|elapsed| *elapsed > 0)
        .unwrap_or(1) as f64;
    let mut next = HashMap::with_capacity(snapshot.details.processes.len());
    let mut list = Vec::new();
    for detail in &snapshot.details.processes {
        let (Some(rx), Some(tx)) = (detail.network_rx_bytes, detail.network_tx_bytes) else {
            continue;
        };
        next.insert(detail.pid, (rx, tx));
        if rx == 0 && tx == 0 {
            continue;
        }
        let info = processes.get(&detail.pid).copied();
        let (rx_rate, tx_rate) = rates(layer, detail, rx, tx, elapsed);
        let name = info.map(|p| p.name.clone()).unwrap_or_else(|| "?".into());
        let user = info
            .and_then(|p| p.user_id.clone())
            .unwrap_or_else(|| "-".into());
        let cmd = info.map(command).unwrap_or_else(|| "?".into());
        list.push(row(detail.pid, name, user, cmd, rx, tx, rx_rate, tx_rate));
    }
    set_shares(&mut list);
    sort_rows(&mut list, layer.sort);
    if list.len() > cfg.processes {
        list.truncate(cfg.processes);
    }
    layer.proc_prev = next;
    layer.proc_prev_time = Some(unix_time);
    finish_selection(layer, list, state)
}

fn command(process: &ProcessInfo) -> String {
    if !process.cmd_full.is_empty() {
        process.cmd_full.join(" ")
    } else if !process.cmd.is_empty() {
        process.cmd.clone()
    } else {
        process.name.clone()
    }
}
