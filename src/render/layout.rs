//! Responsive section height planning for the net layout.

use super::config::Config;

pub(crate) struct Plan {
    pub compact: bool,
    pub show_details: bool,
    pub summary_height: u16,
    pub interfaces_height: u16,
    pub processes_height: u16,
}

pub(crate) fn plan(height: u16, width: u16, cfg: &Config, compact_override: Option<bool>) -> Plan {
    let compact = compact_override.unwrap_or(cfg.compact) || height < 18 || width < 72;
    let show_details = !compact && (cfg.show_routes || cfg.show_dns) && height >= 20;
    let summary_height = if compact {
        3u16.min(height)
    } else {
        cfg.summary_height.clamp(3, 10).min(height)
    };
    let remaining = height.saturating_sub(summary_height);
    let interfaces_height = if compact {
        (remaining / 2).max(3).min(remaining)
    } else {
        let reserve = if show_details { 4 } else { 0 };
        let capped = cfg
            .interfaces_height
            .clamp(3, 20)
            .min(remaining.saturating_sub(reserve));
        capped.max(remaining.min(3))
    };
    let left = remaining.saturating_sub(interfaces_height);
    let processes_height = if compact {
        left
    } else if show_details {
        let capped = cfg
            .processes_height
            .clamp(3, 20)
            .min(left.saturating_sub(4));
        capped.max(left.min(3))
    } else {
        left
    };
    Plan {
        compact,
        show_details,
        summary_height,
        interfaces_height,
        processes_height,
    }
}
