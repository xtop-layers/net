//! Description derived from the embedded layer manifest.

use xtop_layer_api::{LayerDescription, LayerManifest};

pub(crate) fn description() -> LayerDescription {
    let manifest: LayerManifest =
        serde_json::from_str(include_str!("../xtop-layer.json")).unwrap_or_default();
    LayerDescription {
        name: manifest.name,
        version: manifest.version,
        kind: manifest.kind,
        description: manifest.description,
        usage: "xtop net".to_string(),
        commands: manifest.commands,
        actions: manifest.actions,
        config: manifest.config,
        state: manifest.state,
    }
}
