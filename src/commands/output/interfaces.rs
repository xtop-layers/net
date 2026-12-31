use super::super::args::Options;
use super::super::sample::{self, InterfaceSample};

pub(crate) fn summary(options: &Options) -> Result<String, String> {
    let all = sample::interfaces()?;
    let visible: Vec<InterfaceSample> = filter(all.clone(), options.all);
    if options.json {
        let payload = serde_json::json!({
            "totals": totals(&all),
            "interfaces": visible,
        });
        return Ok(format!(
            "{}\n",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        ));
    }
    let totals = totals(&all);
    let mut out = format!(
        "RX {} ({} pkts)  TX {} ({} pkts)  errors {}  dropped {}  interfaces {}\n",
        crate::render::format::bytes(totals["rx_bytes"].as_u64().unwrap_or(0)),
        crate::render::format::count(totals["rx_packets"].as_u64().unwrap_or(0)),
        crate::render::format::bytes(totals["tx_bytes"].as_u64().unwrap_or(0)),
        crate::render::format::count(totals["tx_packets"].as_u64().unwrap_or(0)),
        crate::render::format::count(
            totals["rx_errors"].as_u64().unwrap_or(0) + totals["tx_errors"].as_u64().unwrap_or(0)
        ),
        crate::render::format::count(
            totals["rx_dropped"].as_u64().unwrap_or(0) + totals["tx_dropped"].as_u64().unwrap_or(0)
        ),
        all.len()
    );
    out.push_str(&super::table::render(&visible));
    Ok(out)
}

pub(crate) fn interfaces(options: &Options) -> Result<String, String> {
    let all = sample::interfaces()?;
    let visible: Vec<InterfaceSample> = filter(all, options.all);
    if options.json {
        let payload = serde_json::json!({ "interfaces": visible });
        return Ok(format!(
            "{}\n",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        ));
    }
    Ok(super::table::render(&visible))
}

fn filter(all: Vec<InterfaceSample>, include_loopback: bool) -> Vec<InterfaceSample> {
    all.into_iter()
        .filter(|iface| include_loopback || iface.name != "lo")
        .collect()
}

fn totals(interfaces: &[InterfaceSample]) -> serde_json::Value {
    let sum = |f: fn(&InterfaceSample) -> u64| interfaces.iter().map(f).sum::<u64>();
    serde_json::json!({
        "rx_bytes": sum(|i| i.rx_bytes),
        "tx_bytes": sum(|i| i.tx_bytes),
        "rx_packets": sum(|i| i.rx_packets),
        "tx_packets": sum(|i| i.tx_packets),
        "rx_errors": sum(|i| i.rx_errors),
        "tx_errors": sum(|i| i.tx_errors),
        "rx_dropped": sum(|i| i.rx_dropped),
        "tx_dropped": sum(|i| i.tx_dropped),
    })
}
