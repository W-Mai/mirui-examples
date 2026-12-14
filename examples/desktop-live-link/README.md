# Desktop Live Link (`mirui` + `mirvm` + `mirui-live` + `mircc`)

Demonstrates transport-agnostic live hot-reload and bidirectional mirroring over TCP with COBS framing. A headless device thread hosts `LiveHost`, while `HostClient` connects through `TransportRegistry`, compiles and streams v1 and v2 `.mirx` modules preserving `Counter` model state, queries the device `LayoutSnapshot`, and receives device-side `ModelDelta` updates.

The manifest pins the framework crates to the 0.61 series on crates.io.

## Run

```bash
cd examples/desktop-live-link
cargo run
```

## Headless Verification

```bash
cd examples/desktop-live-link
cargo test
```
