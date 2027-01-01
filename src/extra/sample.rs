use sinf::network::Networks;

use super::types::{ConnectionRow, NeighborRow};

pub(super) fn sample() -> Result<(Vec<ConnectionRow>, Vec<NeighborRow>), String> {
    let networks = Networks::new_with_refreshed_list().map_err(|error| error.to_string())?;
    let connections = networks
        .connections()
        .into_iter()
        .map(|connection| ConnectionRow {
            protocol: connection.protocol,
            local: connection.local_address,
            remote: connection.remote_address,
            state: connection.state,
            uid: connection.uid,
        })
        .collect();
    let neighbors = networks
        .neighbors()
        .into_iter()
        .map(|neighbor| NeighborRow {
            ip: neighbor.ip.to_string(),
            mac: neighbor
                .mac_address
                .map(|mac| mac.to_string())
                .unwrap_or_else(|| "-".to_string()),
            interface: neighbor.interface.unwrap_or_else(|| "-".to_string()),
            state: neighbor.state.to_string(),
            router: neighbor.is_router,
        })
        .collect();
    Ok((connections, neighbors))
}
