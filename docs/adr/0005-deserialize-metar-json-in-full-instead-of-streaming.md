---
id: ADR-0005
title: "Deserialize METAR JSON in full instead of streaming"
status: Accepted
author: Donald Gifford
created: 2026-11-29
---

<!-- markdownlint-disable-file MD025 MD041 -->

# ADR-0005: Deserialize METAR JSON in full instead of streaming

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

The firmware reads the whole METAR response into memory and deserialises it
with `serde_json` into typed structs, instead of stream-parsing it as the
original does.

<!--docz:summary:end-->

<!--docz:context:start-->
## Context

The original project stream-parses the aviationweather.gov response SAX-style
because the ESP8266 has about 40KB of free heap. Streaming parsers are harder
to write, test and change. The ESP32-C3 (ADR-0001) has 400KB of SRAM.

<!--docz:context:end-->

<!--docz:decision:start-->
## Decision

Buffer the full HTTP response body, then call
`serde_json::from_str::<Vec<MetarReport>>`. `MetarReport` keeps only the fields
the display uses (`icaoId`, `fltCat`, `wspd`, `wgst`, `wxString`); serde
ignores the rest. The parsing function lives in the core crate.

### Supporting Data

The response is one JSON object per requested airport. Only five fields per
airport are retained after parsing, so the lasting allocation is small; the
peak is the response body plus the parsed vector.

<!--docz:decision:end-->

<!--docz:consequences:start-->
## Consequences

<!--docz:positive:start-->
### Positive

- Parsing is a few lines of typed code, tested on the host against sample
  responses.
- Optional and null fields are handled by `Option` rather than by parser state.

<!--docz:positive:end-->

<!--docz:negative:start-->
### Negative

- Peak memory grows with the number of airports, since the whole body is held
  at once.

<!--docz:negative:end-->

<!--docz:neutral:start-->
### Neutral

- A very large airport list could be fetched in batches if memory ever becomes
  a problem; nothing in the core API prevents that.

<!--docz:neutral:end-->
<!--docz:consequences:end-->

<!--docz:alternatives:start-->
## Alternatives Considered

- **Streaming (SAX-style) parsing, as in the original.** Bounded memory, but
  only necessary on a chip with a tenth of the RAM.
- **Requesting a smaller format.** The API's raw-text format would need a
  METAR text parser, and the flight category is not in the raw report.

<!--docz:alternatives:end-->

<!--docz:references:start-->
## References

- [RFC-0001](../rfc/0001-port-led-sectional-to-rust-on-esp32.md), [ADR-0001](0001-target-the-esp32-c3.md), [ADR-0003](0003-split-host-testable-core-library-from-firmware-crate.md)
- [FAA METAR API](https://aviationweather.gov/data/api/)

<!--docz:references:end-->
