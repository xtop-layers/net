# Smart Layer architecture (xtop-layer-net)

This document is the source of truth for the structure of the `xtop-layer-net`
repository. It mirrors the modular architecture rules of the xtop kernel
(`xtop-cli/xtop/docs/architecture.md`) and describes the code that exists
today and the shape new code must keep.

## 1. System shape

`xtop-layer-net` is a native xtop layer: a persistent process that speaks
line-delimited `LayerRequest`/`LayerResponse` JSON from `xtop-layer-api`.
`main.rs` only forwards stdin lines to `handle()` in `lib.rs`; all behaviour
lives in the library.

The layer depends only on:

- `xtop-layer-api` for the request/response, scene and state/manifest types;
- `xtop-addon-api` for the shared `SystemSnapshot` data model;
- `sinf` for direct one-shot samples (quick commands and the cached
  connections/neighbours sampler).

The kernel never imports layer code and the layer never imports kernel code.
The layer can add data by deriving it from the snapshot or by sampling
`sinf`/host files itself (with a cache when the sample has a cost); it must not
require kernel or API changes for layer-local features.

Dependency direction inside the layer:

```
main -> lib -> app -> actions/commands/render -> extra
                    render -> config/details/format/history/...
```

`extra` is the only owner of direct `sinf` socket/neighbour sampling; render
modules only read cached `ExtraData`. `commands` sample `sinf` directly for
one-shot CLI output. No module performs blocking sampling inside a render loop
unless it is cached through `ExtraData::refresh_if_stale`.

Two interactive views share the same persistent state:

- `Dashboard` — overview, interface table, selected-interface detail, Wi-Fi,
  processes, routes and DNS/resolver;
- `Sockets` — overview, connections (listeners highlighted) and neighbours.

## 2. Source file rule: maximum 100 lines

### 2.1 Scope and counting

Every hand-written source file under `src/` and `tests/` (`*.rs`) and every
helper under `scripts/` (`*.sh`, `*.ps1`) must have a maximum of
**100 physical lines** as reported by `wc -l`. Comments, attributes, blank
lines and inline tests count.

Out of scope: documentation (`*.md`), manifests (`Cargo.toml`,
`xtop-layer.json`), lockfiles, JSON/JSONC assets, fixtures and binary test
data (`tests/fixtures/`), and generated files (`target/`).

### 2.2 Splitting procedure

When a source file exceeds 100 lines:

1. Create a directory named after the file's responsibility/feature in
   `snake_case` (or extend the existing directory).
2. Move the file to `<feature>/mod.rs`; keep it as an entry/re-export layer.
3. Move the implementation into named files next to it (`rows.rs`,
   `values.rs`, `lines.rs`, `checks.rs`, `parse.rs`, `table.rs`, ...).
4. If a child file still exceeds 100 lines, split it recursively into
   `<subfeature>/mod.rs` plus files inside that directory.
5. Stop only when every in-scope file is at most 100 lines.

A module is a feature, not a file-size accident. Do not keep both
`feature.rs` and `feature/`; once a split is needed, use `feature/mod.rs`.

### 2.3 Naming and module rules

- Names describe a responsibility (`alerts`, `history`, `sockets`,
  `iface_detail`, `overview`, `process_list`), never `part1`, `misc`,
  `utils` or `common`.
- `mod.rs` contains declarations, re-exports and minimal glue; logic belongs
  in named sibling files.
- Preserve existing module paths with `pub(crate) use` / `pub use` from the
  new `mod.rs` when splitting.
- Imports use full module paths (`crate::...` across areas, `super::...`
  within a feature).
- Tests follow the same 100-line rule and are split by scenario
  (`tests/render/features/{alerts,config,processes,resolv,sockets,thresholds,ui}.rs`).
- Splitting is a module refactor: do not add crates, dependencies or public
  APIs to satisfy the line limit.

### 2.4 Enforcement and migration

`scripts/structure.sh` is the 100-line gate. It checks every in-scope file
against the limit and fails when a file outside `scripts/structure-allowlist.txt`
exceeds it or when an allowlist entry is stale (missing or already compliant).
The allowlist is empty and only shrinks; do not add entries. `scripts/ci.sh`
runs `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo test` and `./scripts/structure.sh`.

### 2.5 Review checklist

- Every in-scope file is at most 100 physical lines.
- The tree matches responsibility names; `mod.rs` is an entry/re-export layer.
- No kernel or `xtop-addon-api`/`xtop-layer-api` change was needed for a
  layer-local feature.
- Expensive sampling (`connections`, `neighbours`) goes through cached
  `ExtraData`, never directly in the render loop.
- Tests are split with the feature and remain green.
- No new crate, dependency or public API was introduced just to split a file.

## 3. Module map

```text
src/
├── main.rs                 # stdin/stdout JSON-line loop
├── lib.rs                  # module declarations and public exports
├── actions/                # interactive action dispatch and selection helpers
├── description.rs          # embedded xtop-layer.json description
├── app/
│   ├── mod.rs              # declarations and re-exports
│   ├── dispatch.rs         # describe/render/command/shutdown dispatch
│   ├── focus.rs            # interface/process focus
│   ├── layer.rs            # persistent NetLayer state and view enum
│   └── sort.rs             # process sort keys (total/rx/tx/rate)
├── extra/
│   ├── mod.rs              # cached ExtraData and refresh policy
│   ├── sample.rs           # sinf connections/neighbours sampling
│   └── types.rs            # connection/neighbour rows
├── commands/               # one-shot CLI commands and sinf samples
└── render/
    ├── mod.rs              # render entry point; borrows request snapshot/theme
    ├── session.rs          # selection sync between requests and layer state
    ├── layout/             # responsive height plan and item counts
    ├── widgets.rs          # scene helper builders
    ├── config/             # Config defaults and JSON parsing
    ├── format/             # units/rates/net/route formatting helpers
    ├── history/            # history types, lifecycle, counters, update, read
    ├── alerts/             # carrier/route/DNS/Wi-Fi/rate/saturation checks
    ├── overview/           # overview stats, spans and Draw sparklines
    ├── iface_detail/       # selected interface lines and text spans
    ├── interfaces/         # responsive wide/compact interface tables
    ├── wifi/               # Wi-Fi, links and listeners panel
    ├── details/            # routes, DNS groups and resolv.conf reader
    ├── process_list/       # process rows, rates and selection
    ├── processes/          # process table and selected-process detail
    ├── sockets/            # connections and neighbours panels
    └── build/              # dashboard, bottom row and sockets scene assembly
```

Do not leave large files next to a directory just to avoid moving them, and
keep the module map above in sync when adding a new responsibility.
