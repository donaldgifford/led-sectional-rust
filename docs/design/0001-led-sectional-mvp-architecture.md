---
id: DESIGN-0001
title: "LED sectional MVP architecture"
status: Approved
author: Donald Gifford
created: 2026-11-29
---

<!-- markdownlint-disable-file MD025 MD041 -->

# DESIGN-0001: LED sectional MVP architecture

<!--toc:start-->
<!-- markdownlint-capture -->
<!-- markdownlint-disable MD013 -->
- [Overview](#overview)
- [Goals and Non-Goals](#goals-and-non-goals)
  - [Goals](#goals)
  - [Non-Goals](#non-goals)
- [Background](#background)
- [Detailed Design](#detailed-design)
  - [Components](#components)
  - [Repository layout](#repository-layout)
  - [Boot sequence](#boot-sequence)
  - [Main loop](#main-loop)
  - [Colour mapping](#colour-mapping)
  - [Status colours](#status-colours)
  - [WiFi provisioning](#wifi-provisioning)
  - [Hardware](#hardware)
- [API / Interface Changes](#api--interface-changes)
- [Data Model](#data-model)
- [Testing Strategy](#testing-strategy)
- [Migration / Rollout Plan](#migration--rollout-plan)
- [Open Questions](#open-questions)
- [References](#references)
<!-- markdownlint-restore -->
<!--toc:end-->

<!--docz:overview:start-->
## Overview

This document describes how the MVP proposed in RFC-0001 is built: a
hardware-independent core library that turns configuration and METAR data into
LED colours, and an ESP32-C3 firmware binary that supplies WiFi, HTTPS, storage
and the LED driver around it.

<!--docz:overview:end-->

## Goals and Non-Goals

<!--docz:goals:start-->
### Goals

- Read the airport list and settings from a TOML config.
- Connect to WiFi, with a captive portal for first-time setup.
- Fetch METAR data every 15 minutes and show flight category colours on a
  WS2812B strip.
- Show high-wind airports in yellow and flash thunderstorm airports white.
- Support legend LEDs and `NULL` (skip) entries.
- Keep all logic that does not need hardware testable on the host.

<!--docz:goals:end-->

<!--docz:non-goals:start-->
### Non-Goals

- MQTT or Home Assistant integration.
- Ambient light sensor and auto-brightness.
- Web Serial configuration.
- Wind alternation (blink) mode.
- OTA updates.

<!--docz:non-goals:end-->

<!--docz:background:start-->
## Background

RFC-0001 covers what the original project does and why it is being ported. The
decisions this design builds on are ADR-0001 (ESP32-C3), ADR-0002
(`esp-idf-svc` with std), ADR-0003 (core/firmware split), ADR-0004 (TOML config
and NVS credentials) and ADR-0005 (full JSON deserialisation).

<!--docz:background:end-->

<!--docz:detailed-design:start-->
## Detailed Design

### Components

```text
┌─────────────────────────────────────────────────────┐
│                    main loop                        │
│                                                     │
│  ┌──────────┐  ┌───────────┐  ┌──────────────────┐ │
│  │  config   │  │   wifi    │  │   metar_client   │ │
│  │  (TOML)   │  │ (STA/AP)  │  │  (HTTPS fetch)   │ │
│  └──────────┘  └─────┬─────┘  └────────┬─────────┘ │
│                      │                  │           │
│                      │                  ▼           │
│  ┌──────────┐        │         ┌──────────────────┐ │
│  │   NVS     │◄──────┤         │  metar           │ │
│  │ (WiFi     │       │         │  (JSON → struct) │ │
│  │  creds)   │       │         └────────┬─────────┘ │
│  └──────────┘        │                  │           │
│                      │                  ▼           │
│                      │         ┌──────────────────┐ │
│                      │         │  led             │ │
│                      │         │  (colours, fx)   │ │
│                      │         └────────┬─────────┘ │
│                      │                  │           │
│                      │                  ▼           │
│                      │         ┌──────────────────┐ │
│                      │         │  led_driver      │ │
│                      │         │  (WS2812B / RMT) │ │
│                      │         └──────────────────┘ │
│             ┌────────┴────────┐                     │
│             │  provisioning   │                     │
│             │ (captive portal)│                     │
│             └─────────────────┘                     │
└─────────────────────────────────────────────────────┘
```

| Module         | Crate    | Responsibility                                                 |
| -------------- | -------- | -------------------------------------------------------------- |
| `config`       | core     | TOML parsing, serde structs, defaults, validation              |
| `metar`        | core     | `MetarReport`, JSON parsing, API URL construction              |
| `led`          | core     | Colours, category mapping, LED buffer, brightness, lightning   |
| `error`        | core     | `thiserror` error type                                         |
| `main`         | firmware | Boot sequence, main loop, timing                               |
| `wifi`         | firmware | STA connection, credential storage in NVS                      |
| `metar_client` | firmware | HTTPS GET to aviationweather.gov                               |
| `led_driver`   | firmware | Writes an `LedState` to the strip through the RMT peripheral   |
| `provisioning` | firmware | SoftAP, captive portal HTTP server, WiFi form                  |

### Repository layout

```text
led-sectional-rust/
├── Cargo.toml                  # Workspace root (member: crates/led-sectional-core)
├── crates/
│   └── led-sectional-core/     # Pure Rust library, builds and tests on the host
│       └── src/
│           ├── lib.rs
│           ├── config.rs
│           ├── metar.rs
│           ├── led.rs
│           └── error.rs
├── firmware/                   # ESP32-C3 binary, its own workspace root
│   ├── Cargo.toml
│   ├── build.rs
│   ├── sdkconfig.defaults
│   ├── rust-toolchain.toml     # nightly + rust-src
│   ├── .cargo/config.toml      # target = riscv32imc-esp-espidf, build-std
│   └── src/
│       ├── main.rs
│       ├── wifi.rs
│       ├── metar_client.rs
│       ├── led_driver.rs
│       └── provisioning.rs
└── cfg.toml.example
```

### Boot sequence

1. Initialise logging, peripherals, the system event loop and NVS.
2. Load the config and create an `LedState` sized to the airport list, set to
   orange (connecting).
3. Resolve WiFi credentials: NVS first, then the TOML `[wifi]` section.
4. With credentials: connect in STA mode, show purple briefly on success, and
   enter the main loop.
5. Without credentials: start the captive portal, which reboots after
   credentials are saved or after a three-minute timeout.

### Main loop

```rust
loop {
    if last_fetch.elapsed() >= fetch_interval {
        match client.fetch(&airport_codes) {
            Ok(reports) => {
                let metars = metar::metars_by_icao(reports);
                let lightning = update_leds_from_metars(
                    led_state, &config.airports, &metars,
                    config.settings.wind_threshold_kt, config.settings.do_winds,
                );
                led_state.set_lightning_indices(lightning);
                last_fetch = Instant::now();
            }
            Err(e) => {
                led_state.set_all(COLOR_FETCH_ERROR);
                // Retry in 60 seconds instead of a full interval.
                last_fetch = Instant::now() - fetch_interval + Duration::from_secs(60);
            }
        }
    }

    if config.settings.do_lightning && led_state.apply_lightning_flash() {
        std::thread::sleep(Duration::from_millis(25));
        led_state.restore_lightning();
    }

    std::thread::sleep(Duration::from_secs(5));
}
```

The first fetch happens immediately, because `last_fetch` starts one interval
in the past.

### Colour mapping

`update_leds_from_metars` walks the airport list in LED order:

- A special code gets its static colour from `special_code_color`: the legend
  codes map to their category colour, `WVFR` to yellow, `NULL` to off, and
  `LTNG` to green with its index added to the lightning list.
- A real airport with a METAR gets `flight_category_color`: the category
  colour, or yellow when the category is VFR, `do_winds` is set and the larger
  of wind speed and gust exceeds `wind_threshold_kt`.
- An airport whose METAR reports a thunderstorm (`wxString` contains `TS`) is
  added to the lightning list.
- Anything else is off (unknown).

Lightning is a save, flash, restore cycle on `LedState`:
`apply_lightning_flash` saves the current colours of the lightning LEDs and
sets them white, and `restore_lightning` puts the saved colours back. The
firmware owns the 25ms delay between the two.

Brightness is applied when the buffer is read for output, by scaling each
channel by `brightness / 255`, so the stored colours stay exact.

### Status colours

| State           | Colour |
| --------------- | ------ |
| Connecting      | Orange |
| WiFi connected  | Purple |
| METAR fetch failed | Cyan |

### WiFi provisioning

Covered by ADR-0004. The portal is an open access point named
`LED-Sectional-Setup` with an HTTP server on port 80: `GET /` serves a form
embedded in the binary, and `POST /connect` parses the form body, stores the
credentials in NVS and triggers a reboot.

### Hardware

| Component          | Recommendation                                    | Approx. cost |
| ------------------ | ------------------------------------------------- | ------------ |
| ESP32-C3 dev board | ESP32-C3 Super Mini or ESP32-C3-DevKitM-1         | $3-8         |
| WS2812B LED string | 50 or 100 count, individually addressable         | $8-15        |
| 5V power supply    | Sized for LED count (60mA per LED at full white)  | $5-10        |
| USB-C cable        | Data-capable, for flashing                        | $3           |
| VFR sectional chart | FAA chart for your region                        | $5-10        |

One wire runs from an ESP32-C3 GPIO (GPIO 2 by default) to the strip's data
input, and the ESP32 and the LED power supply share a ground. See
`docs/HARDWARE.md` for the build guide.

<!--docz:detailed-design:end-->

<!--docz:api-changes:start-->
## API / Interface Changes

The public surface of `led-sectional-core`:

- `config`: `Config::from_toml`, `Config::num_leds`,
  `Config::metar_airport_codes`, `is_special_code`, and the `Config`,
  `Settings`, `WifiConfig` and `Airport` structs.
- `metar`: `MetarReport` (with `has_thunderstorm` and `max_wind`),
  `parse_metars`, `build_metar_url`, `metars_by_icao`.
- `led`: `Color`, the `COLOR_*` constants, `LedState`,
  `flight_category_color`, `special_code_color`, `update_leds_from_metars`.
- `error`: `Error` and `Result`.

The configuration file:

```toml
[settings]
brightness = 20
request_interval_secs = 900
wind_threshold_kt = 25
do_lightning = true
do_winds = true
data_pin = 2

[wifi]
# ssid = "MyNetwork"
# password = "MyPassword"

[[airports]]
code = "LIFR"

[[airports]]
code = "KSFO"

[[airports]]
code = "NULL"
```

Each `[[airports]]` entry is one LED, in strip order.

<!--docz:api-changes:end-->

<!--docz:data-model:start-->
## Data Model

- **METAR report.** The fields kept from each API object are `icaoId`,
  `fltCat`, `wspd`, `wgst` and `wxString`. All but the identifier are optional.
- **NVS.** Namespace `wifi`, keys `ssid` and `pass`.
- **LED buffer.** One `Color` per configured airport, plus the list of
  lightning indices and their saved colours.

Nothing else is persisted; METAR data is refetched after every boot.

<!--docz:data-model:end-->

<!--docz:testing:start-->
## Testing Strategy

- **Core crate:** unit tests on the host for config parsing (full, partial,
  defaults, validation, airport filtering), METAR parsing (valid, empty, null
  fields, thunderstorm detection, wind), colour mapping (each category, wind
  override, special codes, full mapping) and lightning state. `just test` runs
  them with nextest.
- **Firmware:** no automated tests. It is verified by flashing a board and
  watching the strip and the serial log.

<!--docz:testing:end-->

<!--docz:rollout:start-->
## Migration / Rollout Plan

There is nothing to migrate from; a board is flashed with `just firmware-run`.
IMPL-0001 tracks the phases and what remains.

<!--docz:rollout:end-->

<!--docz:open-questions:start-->
## Open Questions

- **Where does the config file live on the device?** The firmware compiles in
  `cfg.toml` from the repository root, or `cfg.toml.example` if there is none,
  so changing airports means rebuilding. The original plan was a flash
  filesystem (LittleFS); that needs a partition table and an upload step.
- **What should `WBNK` show?** It is treated as a special code and excluded
  from the METAR request, but has no colour of its own, so its LED stays off
  until wind alternation exists.
- **Should a failed WiFi connection fall back to the captive portal?** Today
  it logs the error and carries on into the main loop.

<!--docz:open-questions:end-->

<!--docz:references:start-->
## References

- [RFC-0001](../rfc/0001-port-led-sectional-to-rust-on-esp32.md)
- [ADR-0001](../adr/0001-target-the-esp32-c3.md), [ADR-0002](../adr/0002-use-esp-idf-svc-with-std-instead-of-bare-metal-esp-hal.md), [ADR-0003](../adr/0003-split-host-testable-core-library-from-firmware-crate.md), [ADR-0004](../adr/0004-configure-via-toml-with-wifi-credentials-in-nvs.md), [ADR-0005](../adr/0005-deserialize-metar-json-in-full-instead-of-streaming.md)
- [IMPL-0001](../impl/0001-led-sectional-mvp.md)
- [esp-idf-svc WiFi example](https://github.com/esp-rs/esp-idf-svc/blob/master/examples/wifi.rs)
- [FAA METAR API](https://aviationweather.gov/data/api/)

<!--docz:references:end-->
