# Desktop Dynamic Module (`mirui` + `mirvm` + `mircc`)

Standalone desktop example consuming published crates.io `mirui 0.59` and `mirvm 0.59` with zero path or git overrides.

## Run

Pre-compiled `modules/hud.mirx` and `modules/hud.bind.rs` are checked in so the host builds and runs immediately:

```bash
cd examples/desktop-dynamic-module
cargo run
```

## Live Hot-Reload Loop

Install `mircc` from crates.io:

```bash
cargo install mircc
```

While `cargo run` is open, edit `modules/hud.rs` (for example change colors, labels, or layout) and recompile:

```bash
mircc compile modules/hud.rs
```

`ModuleResourcesPlugin::watch_file` detects the updated `modules/hud.mirx`, swaps the UI tree in place, and preserves live `Telemetry` model state (`rpm` and `sport_mode`).

## Headless Verification

```bash
cargo test
```
