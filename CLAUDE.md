# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

LED Sectional aviation weather display — ESP32-C3 (RISC-V) Rust conversion of [WKHarmon/led-sectional](https://github.com/WKHarmon/led-sectional). Fetches METAR data from aviationweather.gov and displays flight category colors (VFR/MVFR/IFR/LIFR) on a WS2812B LED strip mapped to airports on a VFR sectional chart.

## Architecture

Workspace with two crates:

- **`crates/led-sectional-core/`** — Pure Rust library. Config parsing (TOML/serde), METAR JSON parsing, flight category→color mapping, LED state management with brightness scaling and lightning animation. Compiles and tests on the host.
- **`firmware/`** — ESP32-C3 binary (NOT in workspace). Depends on core + `esp-idf-svc`. Contains WiFi STA connection, WS2812B LED driver (`ws2812-esp32-rmt-driver`), HTTPS METAR client, and captive portal WiFi provisioning.

## Build Commands

Tasks run through [just](https://just.systems/); `just` with no arguments lists
every recipe. There is no Makefile.

### Core library (host — all tests run here)

```bash
just build      # cargo build --workspace
just clippy     # cargo clippy --workspace --all-targets -- -D warnings
just test       # cargo nextest run --workspace
just fmt-check  # rustfmt (host + firmware) and taplo, check only
just check      # pre-commit gate: fmt-check, clippy, test
just ci         # everything CI runs, plus the YAML/Markdown/workflow linters
```

### Firmware (ESP32-C3 cross-compilation)

```bash
just firmware-build  # cargo build in firmware/, on nightly
just firmware-run    # build + flash + serial monitor
```

### Run a single test

```bash
just test -E "'test(=metar::tests::parse_valid_json)'"
```

## Development Environment

Managed via [mise](https://mise.jdx.dev/). Run `mise install` to set up Rust 1.100, `just`, the lint and test tools, and the firmware tools `ldproxy` and `espflash`.

The firmware crate uses a dated `nightly` Rust (pinned in `firmware/rust-toolchain.toml`) for `build-std` support. The core library works with stable Rust. Under mise, plain `cargo` always runs the host toolchain and ignores that file, so build the firmware through the `just firmware-*` recipes, which pass `cargo +<channel>`.

ESP-IDF v5.3.3 is auto-downloaded on first firmware build.

## Key Design Decisions

- Config via TOML file (`cfg.toml.example`) instead of hardcoded values
- WiFi credentials stored in NVS (flash key-value store), not in config file
- Captive portal provisioning (SoftAP + HTTP form) for first-time WiFi setup
- Full JSON deserialization (not streaming) since ESP32-C3 has 400KB SRAM
- `thiserror` for error types, no `.unwrap()` in library code
- `SAFETY` comments on all `unsafe` blocks (only `esp_restart()` calls)
