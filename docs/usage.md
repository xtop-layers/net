# Using xtop-layer-net

## Launch

```bash
xtop layer install /path/to/net --force   # build and stage locally
xtop net                                  # Dashboard (default view)
xtop layer use net                        # make net the default TUI layer
xtop layer run net                        # explicit launch
xtop layer use system                     # return to the native system layer
```

`xtop net` starts the persistent layer process and receives a fresh snapshot
on every host tick. The layer keeps its history, selection, sort, view and
cached socket/neighbour samples between ticks.

## Views

### Dashboard

| Section | What it shows |
|---|---|
| Network overview | RX/TX rates, packet rate, error/drop % and rate, totals, active/total interfaces, Wi-Fi count, default route, socket/neighbour summary (`sock N/ML tcp/udp`, `nbr N/R`), averages, session peaks, average bytes per packet, active alerts and four `Draw` sparklines (RX, TX, errors/drops, packets) with peak labels. |
| Interfaces | Responsive table: state, IPs, RX/TX rates, packet rates, totals, errors/drops, link details and per-interface history sparkline (`HIST`). The selected row is highlighted and the table scrolls around the selection. |
| Interface detail | Selected interface: IPv4/IPv6, MAC, operational state, carrier, carrier changes, duplex, MTU, speed, byte/packet/multicast/collision/error/drop counters, utilization, average packet size, averages, peaks and mini RX/TX history. |
| Wi-Fi, links & listeners | Wireless entries with signal bar, dBm, quality, frequency/channel/band and weak warning; wired link status (carrier/MAC/carrier changes); sampled listening sockets. |
| Network processes | Top TCP processes with cumulative and per-tick RX/TX rates, share of total traffic, sort cycling (total/rx/tx/rate), and selected-process PID/user/command/total/rate/share detail. |
| Routes | Default-route summary, IPv4/IPv6 family column, default-row highlight, translated flags (`U`, `G`, `H`, `D`, `M`, `S`, `!`), gateway/interface/metric. |
| DNS and links | IPv4/IPv6 grouping, private/duplicate markers, plus `/etc/resolv.conf` search domains, options and resolver origin (fallback to snapshot DNS). |
| Connections & Neighbors | Shown in the bottom area when vertical space allows, or in the dedicated Sockets view; fills remaining space with cached local `sinf` data. |

### Sockets (`v`)

Press `v` to switch to the sockets view: shared overview summary plus a
connections table (LISTEN rows highlighted and sorted first, local/remote
endpoint, state, protocol, UID) and a neighbours/ARP/NDP table (IP, MAC,
interface, state, router). Press `v` again to return to the Dashboard.

## Keys and actions

Selection starts on the **interface table**, so `j`/`k` (or `up`/`down`)
switch interfaces immediately without pressing `Tab`. `h`/`l` (or
`left`/`right`) switch interfaces from any focus, including while you are
moving through processes. `Tab` changes focus between interfaces and
processes (`j`/`k` then select processes and show their detail line).

| Key | Action id | Meaning |
|---|---|---|
| `r` | `refresh` | Clear history buffers, session peaks and rate baselines. |
| `c` | `toggle_compact` | Toggle compact responsive layout. |
| `v` | `toggle_view` | Toggle Dashboard / Sockets view. |
| `tab` | `toggle_focus` | Switch selection focus interfaces ↔ processes. |
| `j`, `down` | `select_next` | Next item in the focused panel. |
| `k`, `up` | `select_prev` | Previous item in the focused panel. |
| `l`, `right` | `select_iface_next` | Next interface regardless of focus. |
| `h`, `left` | `select_iface_prev` | Previous interface regardless of focus. |
| `s` | `cycle_sort` | Cycle process sort: total, rx, tx, current rate. |
| `?` | — | Toggle layer help overlay. |
| `q`, `esc` | — | Quit the layer view. |

## Layout and compact mode

Below 18 rows, below 72 columns, or with `compact: true`, the layout drops
interface detail, Wi-Fi/links/listeners, routes/DNS and dashboard sockets and
uses compact interface/process columns. Panel heights are planned from the
configured heights and the actual item counts, so small inventories do not
leave large blank panels; leftover vertical space receives the dashboard
connections/neighbours row and the Sockets view fills all remaining height.

## Fluidity

The layer borrows the request snapshot/theme and renders in ~0.3 ms in release
mode; socket/neighbour sampling is cached (`sample_interval_ms`, default
2000 ms). The host tick controls repaint cadence (xtop default 1000 ms). For a
more fluid dashboard set:

```bash
xtop config set update_interval_ms 250
```

See [configuration.md](configuration.md) for thresholds and options and
[cli.md](cli.md) for every command and flag.
