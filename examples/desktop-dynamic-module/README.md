# Desktop Dynamic Module (`mirui` + `mirvm` + `mircc`)

A WGPU dashboard with an RPM counter and Street and Sport modes. The module installer registers a card stylesheet and a Pulse animation system. Changing modes animates the badge color and shows or hides the boost banner.

Use framework crates and a `mircc` compiler that support the same module ABI. The manifest pins the framework crates to the 0.61 series.

## Run

The host loads `modules/hud.mirx` by token and installs its default setup before mounting the panel.

```bash
cd examples/desktop-dynamic-module
cargo run
```

## Live hot reload

While the desktop app is running, edit `modules/hud.rs` and recompile it from the example directory.

```bash
mircc compile modules/hud.rs --name hud --out-mirx modules/hud.mirx --out-bind modules/hud.bind.rs
```

`ModuleResourcesPlugin::with_watched_file_fallback` reloads the UI while preserving `Telemetry` state. Rebuild the desktop host after changing any exports used through the generated bindings.

## Headless Verification

The test checks the stylesheet, Pulse progression, model state across reload, and idempotent system registration.

```bash
cargo test
```
