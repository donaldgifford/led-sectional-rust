---
id: RFC-0001
title: "Port led-sectional to Rust on ESP32"
status: Accepted
author: Donald Gifford
created: 2026-11-29
---

<!-- markdownlint-disable-file MD025 MD041 -->

# RFC-0001: Port led-sectional to Rust on ESP32

<!--toc:start-->
<!-- markdownlint-capture -->
<!-- markdownlint-disable MD013 -->
- [Summary](#summary)
- [Problem Statement](#problem-statement)
  - [Supporting Data](#supporting-data)
- [Proposed Solution](#proposed-solution)
  - [Post-MVP features](#post-mvp-features)
- [Alternatives Considered](#alternatives-considered)
- [Risks and Mitigations](#risks-and-mitigations)
- [Success Criteria](#success-criteria)
- [References](#references)
<!-- markdownlint-restore -->
<!--toc:end-->

<!--docz:summary:start-->
## Summary

Convert [WKHarmon/led-sectional](https://github.com/WKHarmon/led-sectional)
from C/Arduino on an ESP8266 to Rust on an ESP32. The device fetches METAR data
from aviationweather.gov and shows each airport's flight category as a colour
on a WS2812B LED strip mounted behind a VFR sectional chart.

<!--docz:summary:end-->

<!--docz:problem:start-->
## Problem Statement

The original project works, but it is an Arduino sketch for an ESP8266 (Wemos
D1 Mini Lite) with the constraints that come with that:

- The airport list and settings are hardcoded, so changing them means editing
  source and reflashing.
- The ESP8266 has about 40KB of free heap, which forces SAX-style stream
  parsing of the METAR JSON.
- None of the logic (parsing, category mapping, animation state) can be tested
  off the device.

### Supporting Data

What the original does, which the port has to reproduce:

1. Boot, mount LittleFS, load config from `/config.json`.
2. Connect to WiFi, using a WiFiManager captive portal if no credentials are
   saved.
3. Every 15 minutes, fetch
   `https://aviationweather.gov/api/data/metar?format=json&ids=KABC,KDEF,...`.
4. Stream-parse the JSON response.
5. Map each METAR's `fltCat` to a colour and set the matching LED.
6. Apply wind and lightning animations in the main loop.

Flight category colours:

| Category | Colour  | Meaning                                         |
| -------- | ------- | ----------------------------------------------- |
| VFR      | Green   | Visual Flight Rules (ceiling >3000ft, vis >5mi) |
| MVFR     | Blue    | Marginal VFR                                    |
| IFR      | Red     | Instrument Flight Rules                         |
| LIFR     | Magenta | Low IFR (worst conditions)                      |
| Wind     | Yellow  | VFR with high winds (>25kt default)             |
| Unknown  | Black   | No data available                               |

The airport list also accepts placeholder codes that fetch no METAR: `NULL`
(LED off), `VFR`/`MVFR`/`IFR`/`LIFR`/`WVFR` (static legend colours), `LTNG`
(lightning demo) and `WBNK` (wind blink demo).

<!--docz:problem:end-->

<!--docz:proposal:start-->
## Proposed Solution

Rewrite the project in Rust for the ESP32-C3, split into a hardware-independent
core library and a thin firmware binary.

The MVP delivers a working sectional that:

1. Reads the airport list and settings from a TOML config.
2. Connects to WiFi, with a captive portal for first-time setup.
3. Fetches METAR data every 15 minutes.
4. Displays flight category colours on a WS2812B strip.
5. Shows high-wind airports in yellow.
6. Flashes thunderstorm airports white.
7. Supports legend LEDs and `NULL` (skip) entries.

Features carried over from the original, and where they land:

| Feature                              | MVP? | Notes                              |
| ------------------------------------ | ---- | ---------------------------------- |
| METAR fetch + parse                  | Yes  | Core functionality                 |
| Flight category → LED colour         | Yes  | Core functionality                 |
| Airport list config                  | Yes  | TOML instead of hardcoded          |
| WiFi connection                      | Yes  | Required for METAR fetch           |
| WiFi provisioning (captive portal)   | Yes  | Improvement over hardcoding        |
| High wind indication (static yellow) | Yes  | Simple colour swap                 |
| Lightning flash animation            | Yes  | White flash on thunderstorms       |
| Legend LEDs                          | Yes  | Static colours for the chart legend |
| Wind alternation mode                | No   | Post-MVP                           |
| Ambient light sensor                 | No   | Post-MVP (needs I2C or ADC)        |
| MQTT / Home Assistant                | No   | Post-MVP                           |
| Web Serial config interface          | No   | Replaced by TOML config for MVP    |

The platform and structure decisions are recorded separately: ADR-0001 (chip),
ADR-0002 (framework), ADR-0003 (crate split), ADR-0004 (configuration and
credentials) and ADR-0005 (JSON parsing). DESIGN-0001 describes the
architecture and IMPL-0001 tracks the work.

### Post-MVP features

Out of scope for the MVP, listed for future work:

| Feature                    | Description                                         | Complexity |
| -------------------------- | --------------------------------------------------- | ---------- |
| REST API for config        | HTTP endpoints to GET/PUT config without reflashing | Medium     |
| Wind alternation mode      | Blink windy LEDs between category colour and yellow | Low        |
| MQTT / Home Assistant      | Publish state, subscribe to commands, discovery     | Medium     |
| Ambient light sensor       | Auto-brightness via TSL2561 (I2C) or photoresistor  | Low        |
| OTA updates                | Flash new firmware over WiFi                        | Medium     |
| Web dashboard              | Status page showing all airports and conditions     | Medium     |
| Multiple LED strip support | Independent strips for sectional and legend         | Low        |
| mDNS                       | Discover the device as `led-sectional.local`        | Low        |
| Config hot-reload          | Reload the TOML file without a reboot               | Low        |
| ESP32-C6 support           | Alternate target for WiFi 6 / Thread                | Low        |

<!--docz:proposal:end-->

<!--docz:alternatives:start-->
## Alternatives Considered

- **Keep the C/Arduino code and only add features.** Leaves the hardcoded
  configuration, the heap pressure and the lack of host tests in place.
- **Rust on the existing ESP8266.** Rust support for the ESP8266 is far behind
  the ESP32 family, and it keeps the 40KB heap constraint.
- **A Raspberry Pi.** Much more hardware, power and boot time than fetching a
  small JSON document and driving one data pin needs.

<!--docz:alternatives:end-->

<!--docz:risks:start-->
## Risks and Mitigations

| Risk | Impact | Likelihood | Mitigation |
| ---- | ------ | ---------- | ---------- |
| WiFi or TLS is unreliable in the Rust ESP stack | High | Low | Use `esp-idf-svc`, which wraps the production ESP-IDF WiFi and mbedTLS stack (ADR-0002) |
| Firmware logic is hard to test without hardware | Medium | High | Keep all pure logic in a host-testable core crate (ADR-0003) |
| The aviationweather.gov response format changes | Medium | Low | Typed deserialisation with optional fields; a failed fetch shows a distinct error colour and retries after 60 seconds |
| The firmware toolchain (nightly, `build-std`, ESP-IDF) breaks | Medium | Medium | Pin ESP-IDF v5.3.3 and keep the firmware out of the host workspace so host CI is unaffected |

<!--docz:risks:end-->

<!--docz:criteria:start-->
## Success Criteria

- A flashed ESP32-C3 with a WS2812B strip shows the correct flight category
  colour for every configured airport and refreshes every 15 minutes.
- First-time WiFi setup needs no source edit or reflash.
- Changing the airport list needs no source edit.
- Config parsing, METAR parsing, colour mapping and lightning state are covered
  by tests that run on the host.

<!--docz:criteria:end-->

<!--docz:references:start-->
## References

- [Original led-sectional project](https://github.com/WKHarmon/led-sectional)
- [FAA METAR API](https://aviationweather.gov/data/api/)
- [ADR-0001](../adr/0001-target-the-esp32-c3.md), [ADR-0002](../adr/0002-use-esp-idf-svc-with-std-instead-of-bare-metal-esp-hal.md), [ADR-0003](../adr/0003-split-host-testable-core-library-from-firmware-crate.md), [ADR-0004](../adr/0004-configure-via-toml-with-wifi-credentials-in-nvs.md), [ADR-0005](../adr/0005-deserialize-metar-json-in-full-instead-of-streaming.md)
- [DESIGN-0001](../design/0001-led-sectional-mvp-architecture.md), [IMPL-0001](../impl/0001-led-sectional-mvp.md)

<!--docz:references:end-->
