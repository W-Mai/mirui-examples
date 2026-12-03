# ESP32-C3 dynamic module

A status panel loaded from embedded MIRX by the `no_std` VM. The host installs the module stylesheet and mounts the panel. A module-defined Pulse system widens the status bar on startup.

## Hardware

The example targets a 160 × 80 ST7735S SPI display in landscape RGB565 mode.

| Signal | ESP32-C3 GPIO |
| --- | --- |
| Backlight (active high) | 2 |
| Reset | 3 |
| MOSI | 4 |
| SCK | 5 |
| CS | 6 |
| D/C | 7 |

## Build

From this directory, build with the Rust toolchain and RV32IMC target selected by `rust-toolchain.toml`.

```sh
cargo build --release
```

The framework checkout must support `ModuleHandle` and the module installer. Set Cargo's git patch overrides to use a compatible sibling checkout during local development.

## Recompile the module

Use a `mircc` that matches the framework's module ABI.

```sh
mircc compile modules/panel.rs --name panel --out-mirx modules/panel.mirx --out-bind modules/panel.bind.rs
cargo build --release
```

The firmware embeds `modules/panel.mirx`. Compilation of the firmware does not require a host-side module compiler.
