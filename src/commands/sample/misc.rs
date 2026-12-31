use sinf::network::Networks;

use super::RouteSample;

pub(crate) fn routes() -> Result<Vec<RouteSample>, String> {
    let networks = Networks::new_with_refreshed_list().map_err(|error| error.to_string())?;
    Ok(networks
        .routes()
        .into_iter()
        .map(|route| RouteSample {
            destination: route.destination.to_string(),
            gateway: route.gateway.to_string(),
            interface: route.interface,
            metric: route.metric,
            prefix_length: route.prefix_length,
        })
        .collect())
}

pub(crate) fn dns() -> Result<Vec<String>, String> {
    let networks = Networks::new_with_refreshed_list().map_err(|error| error.to_string())?;
    Ok(networks
        .dns_servers()
        .into_iter()
        .map(|server| server.to_string())
        .collect())
}
