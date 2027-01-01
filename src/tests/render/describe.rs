use xtop_layer_api::LayerRequest;

use crate::{handle, NetLayer};

#[test]
fn describe_returns_manifest_metadata() {
    let mut layer = NetLayer::new();
    let response = handle(&mut layer, LayerRequest::describe("net", None).with_id(5));
    let description = response.description.expect("description");
    assert_eq!(description.name, "net");
    assert_eq!(description.commands.len(), 5);
    assert_eq!(description.actions.len(), 9);
    assert!(description.config.fields.len() >= 8);
    let keys: Vec<&str> = description
        .config
        .fields
        .iter()
        .map(|field| field.key.as_str())
        .collect();
    for key in [
        "weak_wifi_dbm",
        "saturation_pct",
        "error_pct",
        "sample_interval_ms",
    ] {
        assert!(keys.contains(&key), "missing config field {key}");
    }
    assert_eq!(description.state.len(), 3);
}
