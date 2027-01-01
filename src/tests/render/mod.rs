mod describe;
mod features;
mod history;
mod scene;
mod snapshot;

use xtop_layer_api::scene::Scene;
use xtop_layer_api::{LayerRequest, Size};

pub(crate) use snapshot::sample_snapshot;

pub(crate) fn render_request(
    snapshot: xtop_addon_api::model::SystemSnapshot,
    width: u16,
    height: u16,
    config: serde_json::Value,
) -> LayerRequest {
    LayerRequest::render(
        "net",
        snapshot,
        Size::new(width, height),
        Default::default(),
        config,
    )
    .with_id(1)
}

pub(crate) fn scene_json(response: xtop_layer_api::LayerResponse) -> (Scene, String) {
    let scene = response.scene.expect("scene");
    let json = serde_json::to_string(&scene).unwrap();
    (scene, json)
}
