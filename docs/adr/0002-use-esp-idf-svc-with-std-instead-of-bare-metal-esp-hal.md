---
id: ADR-0002
title: "Use esp-idf-svc with std instead of bare-metal esp-hal"
status: Accepted
author: Donald Gifford
created: 2026-11-29
---

<!-- markdownlint-disable-file MD025 MD041 -->

# ADR-0002: Use esp-idf-svc with std instead of bare-metal esp-hal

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

The firmware is built on `esp-idf-svc`, the `std` Rust bindings over ESP-IDF,
and drives the LEDs with `ws2812-esp32-rmt-driver`. The project depends on
reliable WiFi and HTTPS, and ESP-IDF's stack is the proven one.

<!--docz:summary:end-->

<!--docz:context:start-->
## Context

There are two ways to write Rust for the ESP32-C3:

- `esp-idf-svc`: Rust on top of ESP-IDF (the C SDK and FreeRTOS), with the full
  standard library.
- `esp-hal`: bare-metal `no_std` Rust, with no C SDK underneath.

The firmware needs a WiFi station and access point, an HTTPS client with a CA
bundle, an HTTP server for the captive portal, persistent key-value storage for
credentials, and precise timing for the WS2812B protocol.

<!--docz:context:end-->

<!--docz:decision:start-->
## Decision

Use `esp-idf-svc` (std), pinned to ESP-IDF v5.3.3, and
`ws2812-esp32-rmt-driver` with its `smart-leds-trait` feature for the LED
strip.

`esp-idf-svc` provides everything on the list above: the WiFi stack, an HTTP
client with TLS, NVS, and an HTTP server, plus `String`, `Vec` and threads from
`std`. The LED driver uses the RMT peripheral to generate WS2812B timing.

### Supporting Data

- `esp-hal` reached 1.0 in October 2025 and is funded by Espressif, but its
  WiFi support is still marked unstable.
- The `esp-idf-svc` WiFi stack is the same C code that runs on millions of
  production ESP32 devices.
- TLS uses mbedTLS with the Mozilla CA bundle, enabled through
  `CONFIG_MBEDTLS_CERTIFICATE_BUNDLE=y` in `sdkconfig.defaults`.

<!--docz:decision:end-->

<!--docz:consequences:start-->
## Consequences

<!--docz:positive:start-->
### Positive

- WiFi, TLS, NVS and the HTTP server are provided and production-proven.
- `std` is available, so the core library needs no `no_std` variant
  (ADR-0003).

<!--docz:positive:end-->

<!--docz:negative:start-->
### Negative

- The build needs nightly Rust with `build-std`, plus `ldproxy`, and downloads
  ESP-IDF on first build.
- First builds are slow and the binary is larger than a bare-metal one.
- The firmware cannot be built or tested in ordinary host CI.

<!--docz:negative:end-->

<!--docz:neutral:start-->
### Neutral

- Tuning happens in `sdkconfig.defaults` (stack sizes, tick rate, CA bundle)
  rather than in Rust.

<!--docz:neutral:end-->
<!--docz:consequences:end-->

<!--docz:alternatives:start-->
## Alternatives Considered

- **`esp-hal` (bare-metal, `no_std`).** Smaller and pure Rust, but unstable
  WiFi is the wrong trade for a device whose whole job depends on WiFi and
  HTTPS. Worth revisiting once its WiFi support is stable.
- **Bit-banging the WS2812B protocol.** Timing is hard to hold under an RTOS;
  the RMT peripheral exists for exactly this.

<!--docz:alternatives:end-->

<!--docz:references:start-->
## References

- [RFC-0001](../rfc/0001-port-led-sectional-to-rust-on-esp32.md), [ADR-0001](0001-target-the-esp32-c3.md)
- [esp-rs/esp-idf-svc](https://github.com/esp-rs/esp-idf-svc)
- [esp-rs/esp-idf-template](https://github.com/esp-rs/esp-idf-template)
- [ws2812-esp32-rmt-driver](https://github.com/cat-in-136/ws2812-esp32-rmt-driver)

<!--docz:references:end-->
