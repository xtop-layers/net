use xtop_layer_api::{LayerOperation, LayerRequest, LayerResponse};

use super::NetLayer;

/// Handle one layer protocol request.
pub fn handle(layer: &mut NetLayer, request: LayerRequest) -> LayerResponse {
    match request.operation {
        LayerOperation::Describe => {
            LayerResponse::description(request.id, crate::description::description())
        }
        LayerOperation::Render => crate::render::handle(layer, &request),
        LayerOperation::Command => {
            if crate::actions::is_action(&request.command) {
                crate::actions::handle(layer, &request)
            } else {
                crate::commands::handle(&request)
            }
        }
        LayerOperation::Shutdown => LayerResponse::ok(request.id),
    }
}
