# xtop-layer-net

Continuous network monitor layer for [xtop](https://github.com/xtop-cli/xtop).
It is a native layer (`xtop-layer-net`) speaking the `xtop-layer-api` JSON
line protocol: it consumes the kernel snapshot plus cached layer-local `sinf`
samples and renders a responsive declarative scene with quick CLI commands.

## Install

```bash
xtop layer install net                  # via the xtop-layers catalog
xtop layer install /path/to/net         # local checkout (builds with cargo)
xtop net                                 # open the monitor
```

The binary is built with `cargo build --release` and staged into
`~/.config/xtop/layers/net/`; xtop itself is never recompiled.

## Quick keys

`?` help · `q`/`esc` quit · `j`/`k` or arrows move selection · `h`/`l` or
left/right switch interfaces from anywhere · `tab` switch interfaces/processes
focus · `v` toggle Dashboard/Sockets · `c` compact · `s` process sort ·
`r` reset history/peaks.

## Documentation

- [Usage guide](docs/usage.md) — views, panels, keys and layout behaviour.
- [CLI reference](docs/cli.md) — every `xtop net` command, flag, lifecycle
  command, config command and interactive action.
- [Configuration](docs/configuration.md) — all keys, defaults, alert thresholds
  and the fluidity tip.
- [Net layer reference](docs/NET.md) — protocol, data sources and scene notes.
- [Architecture](docs/architecture.md) — modular layout and the 100-line rule.

## Development

```bash
./scripts/ci.sh        # fmt + clippy + tests + 100-line structure gate
./scripts/structure.sh # source file line-limit gate only
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). Xscriptor-authored material is GPL;
user contributions remain under their license. Third-party layers, providers
and addons are independent works speaking the documented protocols.
