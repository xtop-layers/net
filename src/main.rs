use std::io::{BufRead, Write};

fn main() {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    let mut layer = xtop_layer_net::NetLayer::new();
    let mut line = String::new();
    loop {
        line.clear();
        let read = match input.read_line(&mut line) {
            Ok(read) => read,
            Err(error) => {
                eprintln!("xtop-layer-net: read error: {error}");
                std::process::exit(1);
            }
        };
        if read == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let request: xtop_layer_api::LayerRequest = match serde_json::from_str(trimmed) {
            Ok(request) => request,
            Err(error) => {
                eprintln!("xtop-layer-net: invalid request: {error}");
                continue;
            }
        };
        let shutdown = request.operation == xtop_layer_api::LayerOperation::Shutdown;
        let response = xtop_layer_net::handle(&mut layer, request);
        let encoded = match serde_json::to_string(&response) {
            Ok(encoded) => encoded,
            Err(error) => {
                eprintln!("xtop-layer-net: encode error: {error}");
                continue;
            }
        };
        if writeln!(output, "{encoded}")
            .and_then(|_| output.flush())
            .is_err()
        {
            break;
        }
        if shutdown {
            break;
        }
    }
}
