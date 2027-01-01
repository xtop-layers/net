use std::collections::HashMap;

use xtop_layer_api::{LayerState, SortState};

use crate::extra::ExtraData;
use crate::render::history::History;

use super::{Focus, Sort};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View {
    Dashboard,
    Sockets,
}

impl View {
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Dashboard => Self::Sockets,
            Self::Sockets => Self::Dashboard,
        }
    }
}

/// Persistent state of one net layer process.
pub struct NetLayer {
    pub(crate) history: History,
    pub(crate) extra: ExtraData,
    pub(crate) view: View,
    pub(crate) selected: usize,
    pub(crate) selected_iface: usize,
    pub(crate) focus: Focus,
    pub(crate) sort: Sort,
    pub(crate) compact_override: Option<bool>,
    pub(crate) last_pids: Vec<u32>,
    pub(crate) last_ifaces: Vec<String>,
    pub(crate) proc_prev: HashMap<u32, (u64, u64)>,
    pub(crate) proc_prev_time: Option<u64>,
}

impl Default for NetLayer {
    fn default() -> Self {
        Self::new()
    }
}

impl NetLayer {
    pub fn new() -> Self {
        Self {
            history: History::new(),
            extra: ExtraData::default(),
            view: View::Dashboard,
            selected: 0,
            selected_iface: 0,
            focus: Focus::Interfaces,
            sort: Sort::Total,
            compact_override: None,
            last_pids: Vec::new(),
            last_ifaces: Vec::new(),
            proc_prev: HashMap::new(),
            proc_prev_time: None,
        }
    }

    pub(crate) fn state(&self) -> LayerState {
        let selection = match self.focus {
            Focus::Processes => self.last_pids.get(self.selected).map(|pid| pid.to_string()),
            Focus::Interfaces => self.last_ifaces.get(self.selected_iface).cloned(),
        };
        LayerState {
            focus: Some(self.focus.name().to_string()),
            selection,
            sort: Some(SortState {
                column: self.sort.column().to_string(),
                descending: true,
            }),
            ..Default::default()
        }
    }

    pub(crate) fn reset_rates(&mut self) {
        self.history.clear();
        self.proc_prev.clear();
        self.proc_prev_time = None;
    }
}
