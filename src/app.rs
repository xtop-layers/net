use xtop_layer_api::{LayerOperation, LayerRequest, LayerResponse, LayerState, SortState};

use crate::render::history::History;

/// Active sort key for the network process table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sort {
    Total,
    Rx,
    Tx,
}

impl Sort {
    pub(crate) fn column(self) -> &'static str {
        match self {
            Self::Total => "total",
            Self::Rx => "rx",
            Self::Tx => "tx",
        }
    }

    pub(crate) fn next(self) -> Self {
        match self {
            Self::Total => Self::Rx,
            Self::Rx => Self::Tx,
            Self::Tx => Self::Total,
        }
    }
}

/// Persistent state of one net layer process.
pub struct NetLayer {
    pub(crate) history: History,
    pub(crate) selected: usize,
    pub(crate) sort: Sort,
    pub(crate) compact_override: Option<bool>,
    pub(crate) last_pids: Vec<u32>,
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
            selected: 0,
            sort: Sort::Total,
            compact_override: None,
            last_pids: Vec::new(),
        }
    }

    pub(crate) fn state(&self) -> LayerState {
        let selection = self.last_pids.get(self.selected).map(|pid| pid.to_string());
        LayerState {
            selection,
            sort: Some(SortState {
                column: self.sort.column().to_string(),
                descending: true,
            }),
            ..Default::default()
        }
    }
}

/// Handle one layer protocol request.
pub fn handle(layer: &mut NetLayer, request: LayerRequest) -> LayerResponse {
    match request.operation {
        LayerOperation::Describe => {
            LayerResponse::description(request.id, crate::description::description())
        }
        LayerOperation::Render => crate::render::handle(layer, &request),
        LayerOperation::Command => {
            if crate::actions::is_action(&request.command) {
                crate::actions::handle(layer, &request)
            } else {
                crate::commands::handle(&request)
            }
        }
        LayerOperation::Shutdown => LayerResponse::ok(request.id),
    }
}
