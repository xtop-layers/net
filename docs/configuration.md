# Configuration

Effective config is read from `~/.config/xtop/layers/net/config.json`, merged
over the schema defaults in `xtop-layer.json`. Manage it with:

```bash
xtop layer config net                         # print effective JSON
xtop layer config net get weak_wifi_dbm       # print one key
xtop layer config net set weak_wifi_dbm -65   # set a value
xtop layer config net reset                   # return to defaults
xtop net --help                               # manifest help with every key/default
```

## Keys

| Key | Type | Default | Clamp | Meaning |
|---|---|---|---|---|
| `compact` | bool | `false` | — | Force compact responsive layout. |
| `interfaces` | int | `16` | 1–16 | Maximum interfaces available in table/detail selection. |
| `processes` | int | `8` | 1–32 | Maximum network processes kept in the table. |
| `history` | int | `60` | 2–300 | History points for sparklines/peaks/averages. |
| `summary_height` | int | `8` | 4–12 | Overview panel height in rows. |
| `interfaces_height` | int | `7` | 3–24 | Interface table maximum height; shrinks to item count. |
| `processes_height` | int | `9` | 3–24 | Process panel maximum height; shrinks to item count. |
| `show_routes` | bool | `true` | — | Show routes panel. |
| `show_dns` | bool | `true` | — | Show DNS/resolver panel. |
| `show_errors` | bool | `true` | — | Show ERR/DROP column in interface table. |
| `weak_wifi_dbm` | int | `-70` | -120–0 | Wi-Fi signal below this dBm is weak (color + alert + `WEAK` tag). Quality below `30%` is also weak. |
| `saturation_pct` | int | `80` | 1–100 | RX/TX utilization at/above this percentage raises a saturation alert. |
| `error_pct` | number | `1.0` | 0–100 | Error+drop percentage of packets at/above which an alert is raised. A rising error/drop rate also alerts. |
| `sample_interval_ms` | int | `2000` | 0–60000 | Cache interval for `sinf` connections/neighbours samples; `0` disables sampling. |

## Alert thresholds

`alert` entries are evaluated on every render from the snapshot and history:

- carrier down (`carrier == false` or state down/lowerlayerdown/notpresent);
- routing table present but no default route;
- no DNS servers in snapshot;
- Wi-Fi weak per `weak_wifi_dbm` / quality `< 30%`;
- errors/drops rising (rate > 0) or high (`error_pct` threshold);
- link utilization `>= saturation_pct`.

The first three alerts are shown in the overview warning line; a `(+N)` suffix
marks additional active warnings.

Example aggressive configuration:

```bash
xtop layer config net set weak_wifi_dbm -65
xtop layer config net set saturation_pct 70
xtop layer config net set error_pct 0.5
xtop layer config net set sample_interval_ms 5000
```

## Fluidity

The layer itself renders in ~0.3 ms release and caches expensive
socket/neighbour sampling. Perceived refresh speed is controlled by the xtop
host tick (default `1000 ms`):

```bash
xtop config set update_interval_ms 250
```

Lower values refresh faster (minimum host clamp is 100 ms); raise
`sample_interval_ms` if you want fewer socket sampling passes.
