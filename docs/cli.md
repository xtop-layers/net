# xtop-layer-net CLI reference

All commands are exposed through xtop once the layer is installed. Every
level supports `--help` (`xtop net --help`, `xtop net <command> --help`, ...).

## Layer commands

### `xtop net`

Opens the interactive TUI (Dashboard view by default).

```bash
xtop net
xtop layer run net
```

### Quick commands

These run one-shot samples with `sinf` and print text or JSON (`--json`).

| Command | Usage | Flags | Notes |
|---|---|---|---|
| `summary` | `xtop net summary [--json] [--all]` | `--json`, `--all` | Totals plus interface list; `--all` includes loopback/inactive. |
| `interfaces` | `xtop net interfaces [--json] [--all]` | `--json`, `--all` | Table with state, IP, MAC, bytes, packets, errors/drops, MTU, speed, Wi-Fi. |
| `processes` | `xtop net processes [--json] [--limit <n>] [--sort <rx\|tx\|total>]` | `--json`, `--limit` (1–100, default 10), `--sort` (`rx`, `tx`, `total`; default `total`) | Processes with TCP byte usage and socket count. |
| `routes` | `xtop net routes [--json]` | `--json` | Routing table summary lines. |
| `dns` | `xtop net dns [--json]` | `--json` | Configured DNS servers, one per line. |

Examples:

```bash
xtop net summary --all
xtop net interfaces --json
xtop net processes --limit 5 --sort rx --json
xtop net routes
xtop net dns --json
```

Errors (unknown command, unknown option, invalid `--sort`/`--limit`, etc.)
exit with code `2` and print a diagnostic to stderr. `summary` and
`interfaces` reject `--limit`/`--sort`; `routes` and `dns` accept only
`--json`.

## Layer lifecycle and configuration

| Command | Usage | Purpose |
|---|---|---|
| `xtop layer install` | `xtop layer install <name\|path\|url> [options]` | Install/build from catalog, local path or git URL. Options: `--repo`, `--binary`, `--manifest`, `--sha256`, `--force`. |
| `xtop layer list` | `xtop layer list` | List installed layers. |
| `xtop layer info` | `xtop layer info net [--json]` | Show manifest metadata (commands, actions, config fields, state). |
| `xtop layer use` | `xtop layer use net` | Make `net` the default TUI layer (`system` restores native). |
| `xtop layer run` | `xtop layer run net` | Run the layer TUI explicitly. |
| `xtop layer remove` | `xtop layer remove net` | Remove the installed layer. |
| `xtop layer config` | `xtop layer config net [show]` | Print effective config JSON. |
| `xtop layer config get` | `xtop layer config net get <key>` | Print one config key as JSON. |
| `xtop layer config set` | `xtop layer config net set <key> <value>` | Set a key (`value` parsed as JSON, else string). |
| `xtop layer config reset` | `xtop layer config net reset` | Remove stored config and return to defaults. |

`xtop net --help` lists every config key with its description and default
directly from `xtop-layer.json`.

## Interactive actions

Sent by keys inside the layer view; each maps to an action id declared in the
manifest and to the `command` operation in the layer protocol.

| Action id | Keys | Description |
|---|---|---|
| `refresh` | `r` | Reset history buffers, session peaks and per-process rate baselines. |
| `toggle_compact` | `c` | Switch full/compact layout. |
| `toggle_view` | `v` | Toggle Dashboard and Sockets/neighbours view. |
| `toggle_focus` | `tab` | Focus interface table or network processes. |
| `select_next` | `j`, `down` | Move selection in the focused panel. |
| `select_prev` | `k`, `up` | Move selection in the focused panel. |
| `select_iface_next` | `l`, `right` | Select next interface regardless of focus. |
| `select_iface_prev` | `h`, `left` | Select previous interface regardless of focus. |
| `cycle_sort` | `s` | Cycle process sort: total → rx → tx → rate. |

Host-level keys: `?` toggles help, `q`/`esc` quits the layer view, `ctrl+c`
quits xtop.

## Config keys

See [configuration.md](configuration.md) for the full table and examples:
`compact`, `interfaces`, `processes`, `history`, `summary_height`,
`interfaces_height`, `processes_height`, `show_routes`, `show_dns`,
`show_errors`, `weak_wifi_dbm`, `saturation_pct`, `error_pct`,
`sample_interval_ms`.

## State

`xtop layer info net` reports state fields `focus`, `selection` and `sort`.
`selection` is the selected interface name while interface focus is active and
the selected PID while process focus is active.
