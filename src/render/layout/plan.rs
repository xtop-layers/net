use super::super::config::Config;
use super::Plan;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Counts {
    pub interfaces: usize,
    pub processes: usize,
}

pub(crate) fn plan(
    height: u16,
    width: u16,
    cfg: &Config,
    compact_override: Option<bool>,
    counts: Counts,
) -> Plan {
    let compact = compact_override.unwrap_or(cfg.compact) || height < 18 || width < 72;
    if compact {
        let summary_height = 4u16.min(height);
        let remaining = height.saturating_sub(summary_height);
        let interfaces_height = (remaining / 2).max(3).min(remaining);
        let processes_height = remaining.saturating_sub(interfaces_height);
        return Plan {
            compact: true,
            show_details: false,
            show_iface_detail: false,
            show_wifi: false,
            show_dashboard_sockets: false,
            summary_height,
            interfaces_height,
            iface_height: 0,
            processes_height,
            details_height: 0,
        };
    }

    let summary_height = cfg.summary_height.clamp(4, 12).min(height);
    let remaining = height.saturating_sub(summary_height);
    let bottom_wanted = cfg.show_routes || cfg.show_dns;
    let show_details = bottom_wanted && height >= 24;
    let detail_wanted = height >= 28;
    let iface_height = if detail_wanted {
        8u16.min(remaining)
    } else {
        0
    };
    let bottom_reserve = if show_details {
        4u16.min(remaining.saturating_sub(iface_height))
    } else {
        0
    };
    let budget = remaining.saturating_sub(iface_height + bottom_reserve);
    let iface_needed = (counts.interfaces.min(cfg.interfaces) as u16).saturating_add(3);
    let iface_cap = cfg.interfaces_height.clamp(3, 20).min(iface_needed.max(3));
    let interfaces_height = iface_cap.min(budget.saturating_sub(3)).max(budget.min(3));
    let left = budget.saturating_sub(interfaces_height);
    let proc_needed = if counts.processes == 0 {
        3
    } else {
        (counts.processes.min(cfg.processes) as u16).saturating_add(5)
    };
    let proc_cap = cfg.processes_height.clamp(3, 20).min(proc_needed);
    let processes_height = proc_cap.min(left).max(left.min(3));
    let fixed = summary_height + interfaces_height + iface_height + processes_height;
    let details_height = if show_details {
        height.saturating_sub(fixed)
    } else {
        0
    };
    Plan {
        compact: false,
        show_details,
        show_iface_detail: detail_wanted,
        show_wifi: detail_wanted && width >= 120,
        show_dashboard_sockets: show_details && details_height >= 13,
        summary_height,
        interfaces_height,
        iface_height,
        processes_height,
        details_height,
    }
}
