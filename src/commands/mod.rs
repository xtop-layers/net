//! Quick one-shot commands exposed as `xtop net <command>`.

mod args;
mod output;
mod sample;

use xtop_layer_api::{LayerRequest, LayerResponse};

pub(crate) fn handle(request: &LayerRequest) -> LayerResponse {
    let id = request.id;
    let command = if request.command.is_empty() {
        "summary"
    } else {
        request.command.as_str()
    };
    let options = match args::Options::parse(command, &request.args) {
        Ok(options) => options,
        Err(error) => return fail(id, 2, &error),
    };
    let result = match command {
        "summary" => output::summary(&options),
        "interfaces" => output::interfaces(&options),
        "processes" => output::processes(&options),
        "routes" => output::routes(&options),
        "dns" => output::dns(&options),
        other => Err(format!(
            "unknown net command '{other}'; run 'xtop net --help'"
        )),
    };
    match result {
        Ok(stdout) => LayerResponse {
            id,
            stdout,
            ..Default::default()
        },
        Err(error) => fail(id, 2, &error),
    }
}

fn fail(id: u64, exit_code: i32, message: &str) -> LayerResponse {
    LayerResponse {
        id,
        exit_code,
        stderr: format!("{message}\n"),
        ..Default::default()
    }
}
