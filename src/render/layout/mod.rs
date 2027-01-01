//! Responsive section height planning for the net layout.

mod plan;

pub(crate) use plan::{plan, Counts};

pub(crate) struct Plan {
    pub compact: bool,
    pub show_details: bool,
    pub show_iface_detail: bool,
    pub show_wifi: bool,
    pub show_dashboard_sockets: bool,
    pub summary_height: u16,
    pub interfaces_height: u16,
    pub iface_height: u16,
    pub processes_height: u16,
    pub details_height: u16,
}
