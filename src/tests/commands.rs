use xtop_layer_api::LayerRequest;

use crate::{handle, NetLayer};

fn run(command: &str, args: &[&str]) -> xtop_layer_api::LayerResponse {
    let mut layer = NetLayer::new();
    let request =
        LayerRequest::command("net", command, args.iter().map(|s| s.to_string()).collect())
            .with_id(3);
    handle(&mut layer, request)
}

#[test]
fn summary_and_interfaces_json_outputs() {
    let summary = run("summary", &["--json"]);
    assert_eq!(summary.exit_code, 0, "stderr: {}", summary.stderr);
    let payload: serde_json::Value = serde_json::from_str(&summary.stdout).unwrap();
    assert!(payload["totals"]["rx_bytes"].is_u64());
    assert!(payload["interfaces"].is_array());

    let interfaces = run("interfaces", &["--all", "--json"]);
    assert_eq!(interfaces.exit_code, 0, "stderr: {}", interfaces.stderr);
    let payload: serde_json::Value = serde_json::from_str(&interfaces.stdout).unwrap();
    let rows = payload["interfaces"].as_array().unwrap();
    for row in rows {
        assert!(row["name"].is_string());
        assert!(row["rx_packets"].is_u64());
    }

    let text = run("interfaces", &[]);
    assert_eq!(text.exit_code, 0, "stderr: {}", text.stderr);
    assert!(text.stdout.contains("IFACE"));
}

#[test]
fn routes_dns_and_processes_commands() {
    let routes = run("routes", &["--json"]);
    assert_eq!(routes.exit_code, 0, "stderr: {}", routes.stderr);
    let payload: serde_json::Value = serde_json::from_str(&routes.stdout).unwrap();
    assert!(payload["routes"].is_array());

    let dns = run("dns", &["--json"]);
    assert_eq!(dns.exit_code, 0, "stderr: {}", dns.stderr);
    let payload: serde_json::Value = serde_json::from_str(&dns.stdout).unwrap();
    assert!(payload["dns"].is_array());

    let processes = run("processes", &["--limit", "2", "--sort", "rx", "--json"]);
    assert_eq!(processes.exit_code, 0, "stderr: {}", processes.stderr);
    let payload: serde_json::Value = serde_json::from_str(&processes.stdout).unwrap();
    assert!(payload["processes"].is_array());
    assert_eq!(payload["limit"], 2);
    assert_eq!(payload["sort"], "rx");
}

#[test]
fn command_errors_return_exit_code_two() {
    let unknown = run("nope", &[]);
    assert_eq!(unknown.exit_code, 2);
    assert!(unknown.stderr.contains("unknown net command"));

    let bad_flag = run("summary", &["--limit", "3"]);
    assert_eq!(bad_flag.exit_code, 2);
    assert!(bad_flag.stderr.contains("not valid"));

    let bad_option = run("interfaces", &["--bogus"]);
    assert_eq!(bad_option.exit_code, 2);
    assert!(bad_option.stderr.contains("unknown option"));

    let bad_sort = run("processes", &["--sort", "nope"]);
    assert_eq!(bad_sort.exit_code, 2);
    assert!(bad_sort.stderr.contains("invalid --sort"));
}
