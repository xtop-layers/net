use super::super::args::Options;
use super::super::sample;

pub(crate) fn routes(options: &Options) -> Result<String, String> {
    let rows = sample::routes()?;
    if options.json {
        let payload = serde_json::json!({ "routes": rows });
        return Ok(format!(
            "{}\n",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        ));
    }
    if rows.is_empty() {
        return Ok("No routes.\n".to_string());
    }
    let mut out = String::new();
    for route in rows {
        let metric = route
            .metric
            .map(|metric| format!(" metric {metric}"))
            .unwrap_or_default();
        let prefix = route
            .prefix_length
            .map(|prefix| format!("/{prefix}"))
            .unwrap_or_default();
        out.push_str(&format!(
            "{} {} via {} dev {}{}\n",
            route.destination, prefix, route.gateway, route.interface, metric
        ));
    }
    Ok(out)
}

pub(crate) fn dns(options: &Options) -> Result<String, String> {
    let servers = sample::dns()?;
    if options.json {
        let payload = serde_json::json!({ "dns": servers });
        return Ok(format!(
            "{}\n",
            serde_json::to_string_pretty(&payload).unwrap_or_default()
        ));
    }
    if servers.is_empty() {
        return Ok("No DNS servers.\n".to_string());
    }
    let mut out = String::new();
    for server in servers {
        out.push_str(&format!("{server}\n"));
    }
    Ok(out)
}
