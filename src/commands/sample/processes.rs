use sinf::system::{Pid, ProcessRefreshKind, RefreshKind, System};

use super::ProcessSample;

pub(crate) fn processes(limit: usize, sort: &str) -> Result<Vec<ProcessSample>, String> {
    let refresh = RefreshKind::nothing().with_processes(
        ProcessRefreshKind::everything()
            .without_root()
            .without_gpu_usage()
            .without_gpu_memory(),
    );
    let sys = System::new_with_specifics(refresh).map_err(|error| error.to_string())?;
    let mut candidates: Vec<(Pid, f32)> = sys
        .processes()
        .iter()
        .map(|(pid, process)| (*pid, process.cpu_usage()))
        .collect();
    candidates.sort_by(|a, b| b.1.total_cmp(&a.1));
    let cap = limit.saturating_mul(3).clamp(16, 48);
    candidates.truncate(cap);
    let mut rows = Vec::new();
    for (pid, _) in candidates {
        let Some(process) = sys.process(pid) else {
            continue;
        };
        let Some(network) = process.network_usage() else {
            continue;
        };
        if network.received_bytes == 0 && network.transmitted_bytes == 0 {
            continue;
        }
        rows.push(ProcessSample {
            pid: pid.as_u32(),
            name: process.name().to_string_lossy().to_string(),
            rx_bytes: network.received_bytes,
            tx_bytes: network.transmitted_bytes,
            total_bytes: network
                .received_bytes
                .saturating_add(network.transmitted_bytes),
            tcp_sockets: network.tcp_sockets,
        });
    }
    rows.sort_by(|a, b| match sort {
        "rx" => b.rx_bytes.cmp(&a.rx_bytes),
        "tx" => b.tx_bytes.cmp(&a.tx_bytes),
        _ => b.total_bytes.cmp(&a.total_bytes),
    });
    rows.truncate(limit);
    Ok(rows)
}
