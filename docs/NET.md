# net layer reference

See also: [usage guide](usage.md), [CLI reference](cli.md),
[configuration](configuration.md), [architecture](architecture.md).

## Protocol

The layer is a persistent native process speaking line-delimited
`LayerRequest`/`LayerResponse` JSON (`xtop-layer-api`). It handles:

- `describe`: returns the manifest description (commands, actions, config
  schema and declared state: `focus`, `selection`, `sort`);
- `render`: uses `request.snapshot`, `request.size`, `request.state`,
  `request.config`, `request.theme` and `request.tick` to return a `Scene`;
- `command`: declared actions (`refresh`, `toggle_compact`, `toggle_view`,
  `toggle_focus`, `select_next`, `select_prev`, `select_iface_next`,
  `select_iface_prev`, `cycle_sort`) or quick CLI commands (`summary`,
  `interfaces`, `processes`, `routes`, `dns`);
- `shutdown`: exits cleanly.

The layer keeps its own state while active: aggregate and per-interface
traffic/error/packet histories, packet/error rate baselines, per-process TCP
rate baselines, selected process and interface indexes, focus, sort key, peak
values, active view (`Dashboard` or `Sockets`), cached connection/neighbour
samples and the compact override. Selection defaults to the interface table
(`j`/`k` switch interfaces immediately; `h`/`l` or arrows switch from any
focus; `tab` focuses processes). It returns `LayerState` updates so xtop keeps
the declared state in sync.

## Views and Draw

The dashboard is a vertical `Split` of panels built from `Text`, `Table`,
`Draw` and nested `Split` nodes. `Draw` is the controlled escape used for the
overview sparklines (RX/TX, errors/drops and packets with peak labels and
theme-derived colors). Panel heights adapt to configured maximums and actual
item counts: small inventories shrink their panel and give space to the
dashboard connections/neighbours row, which is shown when the bottom area can
hold both routes/DNS and sockets. The selected-interface panel shares a row
with the Wi-Fi/links/listeners panel on wide terminals.

Sizes are responsive: below 18 rows or 72 columns (or with `compact: true`) the
layout drops detail, Wi-Fi, routes, DNS and dashboard sockets, using compact
interface/process columns and scrolling tables around the selection.

`toggle_view` (`v`) switches to the sockets view: the same overview summary
plus a connections table (listen state highlighted, sorted first) and a
neighbours (ARP/NDP) table. Those panels read cached `ExtraData` sampled with
`sinf` every `sample_interval_ms` (0 disables sampling) so the render loop
never performs blocking socket/neighbour collection.

## Configuration and help

The manifest `config` schema is the source of help text: `xtop net --help`
prints every key, description and default; `xtop layer info net` shows field
counts; `xtop layer config net` reads/updates the effective JSON. Thresholds:

- `weak_wifi_dbm` (default `-70`): signal in dBm below which Wi-Fi is weak
  (also honors a quality floor below `30%`);
- `saturation_pct` (default `80`): RX/TX link utilization percentage at or
  above which an interface is flagged saturated;
- `error_pct` (default `1.0`): error+drop percentage of packets at or above
  which an error alert is raised (a rising error/drop rate also alerts);
- `sample_interval_ms` (default `2000`): cache interval for socket/neighbour
  samples; `0` disables sampling.

Full table and examples: [configuration.md](configuration.md).

## Data sources

For interactive rendering the layer uses the kernel `SystemSnapshot`
(`networks` bytes/rates/packets/multicast/collisions/errors, `details.networks`
link state and wireless, `details.routes`, `details.dns_servers`,
`details.processes` TCP accounting). The layer derives utilization, error/drop
rates and percentages, average bytes per packet, session averages/peaks,
per-process rates, route flags/families and alerts locally. `/etc/resolv.conf`
is read directly by the layer for search domains, options and resolver origin
(falling back to snapshot DNS when unavailable). Quick CLI commands and the
cached sockets view sample `sinf` directly. No kernel or API changes are needed
for layer-local features. See [architecture.md](architecture.md) for the
module layout and 100-line rule.
