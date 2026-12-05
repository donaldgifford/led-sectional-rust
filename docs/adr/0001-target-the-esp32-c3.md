---
id: ADR-0001
title: "Target the ESP32-C3"
status: Accepted
author: Donald Gifford
created: 2026-11-29
---

<!-- markdownlint-disable-file MD025 MD041 -->

# ADR-0001: Target the ESP32-C3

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

The firmware targets the ESP32-C3. It is a RISC-V chip, so it builds with the
standard Rust toolchain, and it has more than enough memory and I/O for
fetching weather data and driving one LED strip.

<!--docz:summary:end-->

<!--docz:context:start-->
## Context

RFC-0001 moves the project off the ESP8266. The replacement needs WiFi, HTTPS,
one GPIO pin for the WS2812B data line, and good Rust support. Within the ESP32
family the candidates differ mainly in CPU architecture (RISC-V or Xtensa),
core count, GPIO count and radio.

<!--docz:context:end-->

<!--docz:decision:start-->
## Decision

Use the ESP32-C3 (target `riscv32imc-esp-espidf`).

- RISC-V is supported by upstream LLVM, so no Espressif fork of the Rust
  compiler is needed.
- A single GPIO pin is all the WS2812B strip needs.
- WiFi 4 is sufficient.
- It is the cheapest option, about $2-4 for a dev board.

### Supporting Data

The C3 has a single RISC-V core at 160MHz and 400KB of SRAM. The original ran
on an ESP8266 with about 40KB of free heap, so the workload fits with a wide
margin.

<!--docz:decision:end-->

<!--docz:consequences:start-->
## Consequences

<!--docz:positive:start-->
### Positive

- No custom compiler toolchain to install or keep up to date.
- Enough memory to deserialise the whole METAR response (ADR-0005).
- Cheap, widely available dev boards (ESP32-C3 Super Mini, ESP32-C3-DevKitM-1).

<!--docz:positive:end-->

<!--docz:negative:start-->
### Negative

- The target is not a tier-1 Rust target, so the firmware builds `std` from
  source with nightly and `build-std`.
- Single core: animation timing and network fetches share one CPU.

<!--docz:negative:end-->

<!--docz:neutral:start-->
### Neutral

- The ESP32-C6 is a drop-in alternative if WiFi 6, Thread or Zigbee are wanted
  later. It uses the same RISC-V toolchain and the same crates.

<!--docz:neutral:end-->
<!--docz:consequences:end-->

<!--docz:alternatives:start-->
## Alternatives Considered

- **ESP32-S3.** Dual-core Xtensa at 240MHz with 45 GPIOs and PSRAM is overkill
  here, and Xtensa is not in upstream LLVM, so it requires Espressif's forked
  Rust compiler.
- **ESP32-C6.** Works equally well, but its extra radios are not needed and it
  costs slightly more. Kept as a future option.
- **Staying on the ESP8266.** Rejected in RFC-0001.

<!--docz:alternatives:end-->

<!--docz:references:start-->
## References

- [RFC-0001](../rfc/0001-port-led-sectional-to-rust-on-esp32.md)
- [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/)

<!--docz:references:end-->
