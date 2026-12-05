---
id: ADR-0003
title: "Split host-testable core library from firmware crate"
status: Accepted
author: Donald Gifford
created: 2026-11-29
---

<!-- markdownlint-disable-file MD025 MD041 -->

# ADR-0003: Split host-testable core library from firmware crate

<!--toc:start-->
<!-- markdownlint-capture -->
<!-- markdownlint-disable MD013 -->
- [Summary](#summary)
- [Context](#context)
- [Decision](#decision)
  - [Supporting Data](#supporting-data)
- [Consequences](#consequences)
  - [Positive](#positive)
  - [Negative](#negative)
  - [Neutral](#neutral)
- [Alternatives Considered](#alternatives-considered)
- [References](#references)
<!-- markdownlint-restore -->
<!--toc:end-->

<!--docz:summary:start-->
## Summary

The code is split into two crates: `led-sectional-core`, a pure Rust library
that builds and tests on any host, and `firmware`, a thin ESP32-C3 binary that
adds hardware integration. The firmware is not a member of the host workspace.

<!--docz:summary:end-->

<!--docz:context:start-->
## Context

The firmware cross-compiles for `riscv32imc-esp-espidf` on nightly with
`build-std` and ESP-IDF (ADR-0002). Code in that crate cannot run under
`cargo test` on a development machine or in ordinary CI. Most of the project's
logic has nothing to do with hardware: parsing configuration, parsing METAR
JSON, mapping flight categories to colours, and tracking lightning state.

<!--docz:context:end-->

<!--docz:decision:start-->
## Decision

Keep all pure logic in `crates/led-sectional-core` and all hardware code in
`firmware/`.

- The workspace root has `led-sectional-core` as its only member and builds on
  stable Rust.
- `firmware/` depends on the core by path, has its own `rust-toolchain.toml`
  (nightly) and `.cargo/config.toml`, and is its own workspace root.
- The core has no ESP or `smart-leds` dependency. It defines its own `Color`
  type, and the firmware converts to `RGB8` at the driver boundary.

### Supporting Data

The core's dependencies are `serde`, `serde_json`, `toml` and `thiserror`.
Its 43 unit tests run on the host in well under a second.

<!--docz:decision:end-->

<!--docz:consequences:start-->
## Consequences

<!--docz:positive:start-->
### Positive

- All logic is covered by fast host tests, with clippy and coverage in CI.
- The core can be published to crates.io by itself.
- The firmware stays small enough to review by reading.

<!--docz:positive:end-->

<!--docz:negative:start-->
### Negative

- Two toolchains (stable and nightly) and two build invocations.
- The firmware is not compiled in CI, so breakage there is found only when
  someone builds it.
- Workspace lints do not reach the firmware crate.

<!--docz:negative:end-->

<!--docz:neutral:start-->
### Neutral

- The core defines the types at the boundary (`Color`, `LedState`); the
  firmware owns timing and I/O.

<!--docz:neutral:end-->
<!--docz:consequences:end-->

<!--docz:alternatives:start-->
## Alternatives Considered

- **A single firmware crate.** Simplest layout, but nothing would be testable
  off the device.
- **One crate with `cfg` gates for host and target.** Keeps one manifest, but
  the toolchain and target settings in `.cargo/config.toml` apply to the whole
  crate, so host builds would fight the cross-compilation setup.
- **Firmware as a workspace member.** A workspace shares one toolchain and
  lockfile, and `cargo build --workspace` on the host would try to build the
  ESP-IDF crates.

<!--docz:alternatives:end-->

<!--docz:references:start-->
## References

- [RFC-0001](../rfc/0001-port-led-sectional-to-rust-on-esp32.md), [ADR-0002](0002-use-esp-idf-svc-with-std-instead-of-bare-metal-esp-hal.md)
- [DESIGN-0001](../design/0001-led-sectional-mvp-architecture.md)

<!--docz:references:end-->
