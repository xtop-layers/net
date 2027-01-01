use crate::app::{Focus, NetLayer};

pub(super) fn focused(layer: &mut NetLayer, forward: bool) {
    match layer.focus {
        Focus::Interfaces => interfaces(layer, forward),
        Focus::Processes => {
            if !layer.last_pids.is_empty() {
                let len = layer.last_pids.len();
                layer.selected = step(layer.selected, len, forward);
            }
        }
    }
}

pub(super) fn interfaces(layer: &mut NetLayer, forward: bool) {
    if !layer.last_ifaces.is_empty() {
        let len = layer.last_ifaces.len();
        layer.selected_iface = step(layer.selected_iface, len, forward);
    }
}

fn step(current: usize, len: usize, forward: bool) -> usize {
    if forward {
        (current + 1) % len
    } else {
        (current + len - 1) % len
    }
}
