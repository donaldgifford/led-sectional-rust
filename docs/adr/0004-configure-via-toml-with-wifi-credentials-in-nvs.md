---
id: ADR-0004
title: "Configure via TOML with WiFi credentials in NVS"
status: Accepted
author: Donald Gifford
created: 2026-11-29
---

<!-- markdownlint-disable-file MD025 MD041 -->

# ADR-0004: Configure via TOML with WiFi credentials in NVS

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

The airport list and settings live in a TOML file. WiFi credentials are kept
out of that file and stored in NVS, and a captive portal collects them on first
boot.

<!--docz:summary:end-->

<!--docz:context:start-->
## Context

The original project hardcodes its airport list and settings, and uses
WiFiManager for credentials. RFC-0001 calls for changing airports without
editing source and for first-time WiFi setup without reflashing. Credentials
also should not sit in a file that gets copied around or committed.

<!--docz:context:end-->

<!--docz:decision:start-->
## Decision

**Settings and airports: TOML.** `cfg.toml.example` documents the format.
Every field has a serde default, so a partial file is valid, and values are
clamped to safe ranges after parsing (`request_interval_secs` to 60-3600,
`wind_threshold_kt` to 0-100).

**WiFi credentials: NVS.** They are stored under the `wifi` namespace with keys
`ssid` and `pass`. The lookup order at boot is:

1. NVS.
2. The optional `[wifi]` section of the TOML config, as a development
   convenience.
3. Neither present: start the captive portal.

**Provisioning: captive portal.** The device starts an open access point named
`LED-Sectional-Setup`, serves an HTML form at `GET /`, stores what is posted to
`POST /connect` in NVS and reboots. If nothing is submitted within three
minutes it reboots and tries again.

### Supporting Data

NVS is the ESP-IDF flash key-value store, provided by `esp-idf-svc` (ADR-0002)
with no extra dependency.

<!--docz:decision:end-->

<!--docz:consequences:start-->
## Consequences

<!--docz:positive:start-->
### Positive

- The config file is human-readable and safe to share.
- First-time setup needs only a phone or laptop.
- Config parsing and validation live in the core crate and are tested on the
  host.

<!--docz:positive:end-->

<!--docz:negative:start-->
### Negative

- NVS is not encrypted by default, so credentials can be read from flash by
  anyone with physical access.
- The portal is an open access point serving plain HTTP, so credentials cross
  it unencrypted.
- Changing WiFi networks means clearing NVS; there is no re-provisioning
  trigger yet.

<!--docz:negative:end-->

<!--docz:neutral:start-->
### Neutral

- The firmware currently compiles `cfg.toml.example` in as its config, so
  changing airports still means rebuilding. Loading the file from flash is
  tracked in IMPL-0001.

<!--docz:neutral:end-->
<!--docz:consequences:end-->

<!--docz:alternatives:start-->
## Alternatives Considered

- **Hardcoded constants, as in the original.** Rejected in RFC-0001.
- **JSON config, as in the original's `/config.json`.** No comments, and
  harder to edit by hand than TOML.
- **Credentials in the TOML file only.** Simple, but puts secrets in a file
  that is meant to be shared and makes first-time setup a reflash.
- **Web Serial configuration.** The original offers it; deferred to post-MVP.

<!--docz:alternatives:end-->

<!--docz:references:start-->
## References

- [RFC-0001](../rfc/0001-port-led-sectional-to-rust-on-esp32.md), [ADR-0002](0002-use-esp-idf-svc-with-std-instead-of-bare-metal-esp-hal.md)
- [DESIGN-0001](../design/0001-led-sectional-mvp-architecture.md)
- [`cfg.toml.example`](../../cfg.toml.example)

<!--docz:references:end-->
