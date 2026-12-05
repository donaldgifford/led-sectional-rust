---
id: IMPL-0001
title: "LED sectional MVP"
status: In Progress
author: Donald Gifford
created: 2026-11-29
---

<!-- markdownlint-disable-file MD024 MD025 MD041 -->

# IMPL-0001: LED sectional MVP

<!--toc:start-->
<!-- markdownlint-capture -->
<!-- markdownlint-disable MD013 -->
- [Objective](#objective)
- [Scope](#scope)
  - [In Scope](#in-scope)
  - [Out of Scope](#out-of-scope)
- [Implementation Phases](#implementation-phases)
  - [Phase 1: Project Scaffolding](#phase-1-project-scaffolding)
    - [Tasks](#tasks)
    - [Success Criteria](#success-criteria)
  - [Phase 2: LED Driver](#phase-2-led-driver)
    - [Tasks](#tasks-1)
    - [Success Criteria](#success-criteria-1)
  - [Phase 3: Configuration System](#phase-3-configuration-system)
    - [Tasks](#tasks-2)
    - [Success Criteria](#success-criteria-2)
  - [Phase 4: WiFi Connectivity](#phase-4-wifi-connectivity)
    - [Tasks](#tasks-3)
    - [Success Criteria](#success-criteria-3)
  - [Phase 5: METAR Fetching and Parsing](#phase-5-metar-fetching-and-parsing)
    - [Tasks](#tasks-4)
    - [Success Criteria](#success-criteria-4)
  - [Phase 6: Flight Category to LED Mapping](#phase-6-flight-category-to-led-mapping)
    - [Tasks](#tasks-5)
    - [Success Criteria](#success-criteria-5)
  - [Phase 7: Wind and Lightning Effects](#phase-7-wind-and-lightning-effects)
    - [Tasks](#tasks-6)
    - [Success Criteria](#success-criteria-6)
  - [Phase 8: WiFi Provisioning (Captive Portal)](#phase-8-wifi-provisioning-captive-portal)
    - [Tasks](#tasks-7)
    - [Success Criteria](#success-criteria-7)
  - [Phase 9: Hardware Integration](#phase-9-hardware-integration)
    - [Tasks](#tasks-8)
    - [Success Criteria](#success-criteria-8)
- [File Changes](#file-changes)
- [Testing Plan](#testing-plan)
- [Dependencies](#dependencies)
- [References](#references)
<!-- markdownlint-restore -->
<!--toc:end-->

<!--docz:objective:start-->
## Objective

Build the MVP described in RFC-0001: an ESP32-C3 that fetches METAR data and
shows flight category colours on a WS2812B strip, with TOML configuration and
captive-portal WiFi setup.

**Implements:** RFC-0001 / DESIGN-0001

Phases 1-8 are complete. Phase 9 covers what is still missing before a flashed
board lights the strip.

<!--docz:objective:end-->

<!--docz:scope:start-->
## Scope

<!--docz:in-scope:start-->
### In Scope

- Workspace with a host-testable core crate and an ESP32-C3 firmware crate
- LED colour constants, buffer, brightness scaling and WS2812B driver wrapper
- TOML configuration parsing with defaults and validation
- WiFi STA connection with credentials in NVS
- METAR fetch over HTTPS and JSON parsing
- Flight category, wind and legend colour mapping
- Lightning flash for thunderstorm airports
- Captive portal WiFi provisioning

<!--docz:in-scope:end-->

<!--docz:out-of-scope:start-->
### Out of Scope

- MQTT / Home Assistant
- Ambient light sensor
- Web Serial configuration
- Wind alternation mode
- OTA updates

<!--docz:out-of-scope:end-->
<!--docz:scope:end-->

## Implementation Phases

Each phase builds on the previous one. A phase is complete when all its tasks
are checked off and its success criteria are met.

---

<!--docz:phase:start-->
### Phase 1: Project Scaffolding

Set up the workspace with the core library crate and the firmware crate. The
core crate compiles and passes clippy on the host.

<!--docz:tasks:start-->
#### Tasks

- [x] Create the workspace root `Cargo.toml` with
  `members = ["crates/led-sectional-core"]`
- [x] Create `crates/led-sectional-core/` with a `lib.rs` stub
- [x] Create `firmware/` with `Cargo.toml` (core by path plus `esp-idf-svc`),
  `.cargo/config.toml` (target `riscv32imc-esp-espidf`, `build-std`),
  `build.rs`, `sdkconfig.defaults`, `rust-toolchain.toml` (nightly with
  `rust-src`) and a minimal `src/main.rs`
- [x] Create `cfg.toml.example` with documented defaults

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- The workspace root builds the core crate
- Clippy passes with warnings denied
- The nextest harness runs
- `firmware/` contains all the ESP-IDF scaffolding files
- `cfg.toml.example` has settings, wifi and airports sections

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:phase:start-->
### Phase 2: LED Driver

LED colour constants and state management in the core crate, and a WS2812B
driver wrapper in the firmware crate.

<!--docz:tasks:start-->
#### Tasks

- [x] Add `led.rs` to the core with a `Color` struct that is RGB8-compatible
  but has no `smart-leds` dependency
- [x] Define the colour constants: VFR, MVFR, IFR, LIFR, WIND, UNKNOWN,
  LIGHTNING, and the status colours CONNECTING, CONNECTED and FETCH_ERROR
- [x] Add `LedState` with `new`, `set`, `set_all`, `get` and
  `brightness_scaled_buffer`
- [x] Add `ws2812-esp32-rmt-driver` and `smart-leds` to the firmware
- [x] Add `firmware/src/led_driver.rs`, which writes an `&LedState` to the
  strip
- [x] Write unit tests for the constants, brightness scaling and set/get

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- `brightness_scaled_buffer()` scales correctly (0 is all off, 255 is full)
- Core build, clippy and tests pass
- `firmware/src/led_driver.rs` exists with the driver wrapper

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:phase:start-->
### Phase 3: Configuration System

Parse the airport list and settings from TOML strings in the core crate.

<!--docz:tasks:start-->
#### Tasks

- [x] Add `toml` and `serde` to the core crate
- [x] Add `config.rs` with `Config`, `Settings`, `WifiConfig` and `Airport`
- [x] Put `serde(default)` on every field so partial configs work
- [x] Add `Config::from_toml`, `Config::num_leds` and
  `Config::metar_airport_codes` (which filters out special codes)
- [x] Clamp values to safe ranges after parsing
- [x] Write unit tests for full config, partial config, defaults, airport
  filtering and validation

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- A full config parses correctly and a partial one falls back to defaults
- `metar_airport_codes()` leaves out NULL, VFR, MVFR, IFR, LIFR, WVFR and LTNG
- `request_interval_secs` is clamped to 60-3600 and `wind_threshold_kt` to
  0-100
- Core build, clippy and tests pass

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:phase:start-->
### Phase 4: WiFi Connectivity

Connect in STA mode with credentials from NVS, or from the TOML file as a
fallback. Firmware crate only.

<!--docz:tasks:start-->
#### Tasks

- [x] Add `firmware/src/wifi.rs` with a `WifiManager` wrapping `EspWifi`
- [x] Add `connect_sta(ssid, password)` with a connection timeout
- [x] Add `is_connected()`
- [x] Add `store_credentials` and `load_credentials` for NVS
- [x] Resolve credentials in `main.rs`: NVS, then TOML, then provisioning

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- NVS credential load and store are implemented
- `main.rs` follows the credential lookup order
- Core build, clippy and tests still pass

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:phase:start-->
### Phase 5: METAR Fetching and Parsing

Parse METAR JSON into Rust structs in the core crate, and fetch it over HTTPS
in the firmware crate.

<!--docz:tasks:start-->
#### Tasks

- [x] Add `serde_json` to the core crate
- [x] Add `metar.rs` with `MetarReport` (serde `rename_all = "camelCase"`)
- [x] Add `parse_metars`, `MetarReport::has_thunderstorm`,
  `MetarReport::max_wind` and `build_metar_url`
- [x] Add `firmware/src/metar_client.rs` with a `MetarClient` over
  `EspHttpConnection` that delegates parsing to the core
- [x] Enable the mbedTLS CA bundle in `sdkconfig.defaults`
- [x] Write unit tests for valid JSON, an empty array, null fields,
  thunderstorm detection and wind calculation

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- `parse_metars()` parses a JSON array of METAR objects
- `has_thunderstorm()` detects `TS` in `wxString`
- `max_wind()` returns the larger of `wspd` and `wgst`
- `build_metar_url()` builds the URL with comma-separated codes
- Core build, clippy and tests pass

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:phase:start-->
### Phase 6: Flight Category to LED Mapping

Map parsed METARs to LED colours. All logic is in the core crate.

<!--docz:tasks:start-->
#### Tasks

- [x] Add `flight_category_color(category, wind_speed, wind_gust,
  wind_threshold, do_winds)`
- [x] Add `special_code_color(code)`, which returns a legend colour or `None`
  for a real airport
- [x] Add `update_leds_from_metars`, which sets the buffer from the airport
  list and a METAR map and returns the lightning indices
- [x] Write unit tests for each category, the wind override, unknown
  categories, special codes and the full mapping

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- Each category maps to its colour
- VFR with winds above the threshold is yellow when `do_winds` is set
- Special codes map correctly and ICAO codes return `None`
- Core build, clippy and tests pass

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:phase:start-->
### Phase 7: Wind and Lightning Effects

Lightning flash state in the core crate, with the firmware driving the timing.
Wind is the static yellow from Phase 6; wind alternation is post-MVP.

<!--docz:tasks:start-->
#### Tasks

- [x] Include `LTNG` positions in the lightning indices
- [x] Add `LedState::set_lightning_indices`
- [x] Add `LedState::apply_lightning_flash`, which sets lightning LEDs white
  and reports whether there were any
- [x] Add `LedState::restore_lightning`
- [x] Flash, sleep 25ms and restore in the main loop, guarded by
  `do_lightning`
- [x] Write unit tests for no lightning, a single flash, multiple flashes and
  restore correctness

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- Lightning LEDs flash white and return to their original colours
- Core build, clippy and tests pass

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:phase:start-->
### Phase 8: WiFi Provisioning (Captive Portal)

On first boot with no stored credentials, start an access point with a web
form for the WiFi SSID and password. Firmware crate only.

<!--docz:tasks:start-->
#### Tasks

- [x] Add `firmware/src/provisioning.rs` with `start_captive_portal`
- [x] Start an open AP with SSID `LED-Sectional-Setup`
- [x] Serve an embedded, mobile-friendly HTML form at `GET /`
- [x] Handle `POST /connect`: parse the form, store credentials in NVS,
  respond, and reboot
- [x] Reboot and retry if nothing is submitted within three minutes
- [x] Enter provisioning from `main.rs` when no credentials are found

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- The form is served and submitted credentials are stored in NVS
- The device reboots after credentials are submitted
- Core build, clippy and tests still pass

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:phase:start-->
### Phase 9: Hardware Integration

Phases 1-8 put every piece in place, but `main.rs` does not yet drive the
strip or read a config from the device. This phase connects them and verifies
the result on a board.

<!--docz:tasks:start-->
#### Tasks

- [x] Get the firmware crate compiling: pin a nightly that can build `std` for
  ESP-IDF, and port `led_driver.rs`, `metar_client.rs` and `provisioning.rs`
  to the `ws2812-esp32-rmt-driver` 0.13 and `esp-idf-svc` 0.51 APIs
- [ ] Apply `CONNECT_TIMEOUT_SECS` in `wifi.rs`; the constant is defined but
  unused, so the STA connection has no timeout of its own
- [x] Construct `LedDriver` in `main.rs` on the configured data pin (GPIO 0-10
  are selectable; anything else falls back to GPIO 2)
- [x] Write the buffer to the strip at each point `main.rs` changes it: boot
  status colours, after a METAR update, on fetch error, and on both sides of
  the lightning flash
- [x] Compile in a board-specific `cfg.toml` when one exists, falling back to
  `cfg.toml.example`
- [x] Add an LED chase build (`just firmware-chase`) for checking the airport
  list against the wiring
- [ ] Load the config from the device at runtime, so changing airports does
  not need a rebuild (see the open question in DESIGN-0001)
- [ ] Decide what a failed WiFi connection does; today it logs and continues
  into the main loop
- [ ] Get an ESP32-C3 board for the existing map: its controller is the
  original kit PCB (led-sectional.kyleharmon.com, Rev. 4), which carries an
  ESP8266 module and cannot run this firmware
- [ ] Build the firmware and flash a board
- [ ] Verify provisioning, fetch, colours and lightning on real hardware

<!--docz:tasks:end-->

<!--docz:criteria:start-->
#### Success Criteria

- `just firmware-build` succeeds
- A flashed board shows the correct colour for each configured airport
- A fresh board can be provisioned through the captive portal
- No `TODO: write to hardware` comments remain in `main.rs`

<!--docz:criteria:end-->
<!--docz:phase:end-->

---

<!--docz:file-changes:start-->
## File Changes

| File | Action | Description |
| ---- | ------ | ----------- |
| `Cargo.toml` | Create | Workspace root |
| `crates/led-sectional-core/src/config.rs` | Create | TOML config structs, parsing, validation |
| `crates/led-sectional-core/src/metar.rs` | Create | `MetarReport`, JSON parsing, URL construction |
| `crates/led-sectional-core/src/led.rs` | Create | Colours, mapping, `LedState`, lightning |
| `crates/led-sectional-core/src/error.rs` | Create | Error type |
| `firmware/src/main.rs` | Create | Boot sequence and main loop; modified in Phase 9 |
| `firmware/src/wifi.rs` | Create | STA connection and NVS credentials |
| `firmware/src/metar_client.rs` | Create | HTTPS METAR fetch |
| `firmware/src/led_driver.rs` | Create | WS2812B driver wrapper |
| `firmware/src/provisioning.rs` | Create | Captive portal |
| `cfg.toml.example` | Create | Example configuration |

<!--docz:file-changes:end-->

<!--docz:testing:start-->
## Testing Plan

- [x] Unit tests for config parsing, METAR parsing, colour mapping and
  lightning state (43 tests, `just test`)
- [x] Clippy with warnings denied on the core crate (`just clippy`)
- [x] Firmware build verified (`just firmware-build`)
- [ ] On-device verification with a board and LED strip

<!--docz:testing:end-->

<!--docz:dependencies:start-->
## Dependencies

Core library:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
thiserror = "2"
```

Firmware:

```toml
[dependencies]
led-sectional-core = { path = "../crates/led-sectional-core" }
esp-idf-svc = { version = "0.51", features = ["binstart", "critical-section"] }
ws2812-esp32-rmt-driver = { version = "0.13", features = ["smart-leds-trait"] }
smart-leds = "0.4"
log = "0.4"

[build-dependencies]
embuild = "0.33"
```

Tooling: nightly Rust with `rust-src`, `ldproxy` and `espflash` for the
firmware; ESP-IDF v5.3.3 is downloaded on the first firmware build. Phase 9
needs an ESP32-C3 board and a WS2812B strip.

<!--docz:dependencies:end-->

<!--docz:references:start-->
## References

- [RFC-0001](../rfc/0001-port-led-sectional-to-rust-on-esp32.md), [DESIGN-0001](../design/0001-led-sectional-mvp-architecture.md)
- [ADR-0001](../adr/0001-target-the-esp32-c3.md), [ADR-0002](../adr/0002-use-esp-idf-svc-with-std-instead-of-bare-metal-esp-hal.md), [ADR-0003](../adr/0003-split-host-testable-core-library-from-firmware-crate.md), [ADR-0004](../adr/0004-configure-via-toml-with-wifi-credentials-in-nvs.md), [ADR-0005](../adr/0005-deserialize-metar-json-in-full-instead-of-streaming.md)
- [esp-rs/esp-idf-template](https://github.com/esp-rs/esp-idf-template)
- [esp-rs/esp-idf-svc](https://github.com/esp-rs/esp-idf-svc)
- [ws2812-esp32-rmt-driver](https://github.com/cat-in-136/ws2812-esp32-rmt-driver)
- [The Rust on ESP Book](https://docs.espressif.com/projects/rust/book/)
- [Original led-sectional project](https://github.com/WKHarmon/led-sectional)

<!--docz:references:end-->
