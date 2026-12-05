# Security

## Reporting Vulnerabilities

Report a vulnerability through GitHub's
[private vulnerability reporting](https://github.com/donaldgifford/led-sectional-rust/security/advisories/new).
Do not open a public issue, pull request or discussion for it.

Only the latest release of `led-sectional-core` and the current `main` branch
of the firmware receive fixes.

## What the Device Handles

- **WiFi credentials** are stored in NVS (the ESP32's flash key-value store),
  not in the config file. NVS is not encrypted by default, so anyone with
  physical access to the board can read them from flash.
- **WiFi provisioning** runs a captive portal on a SoftAP with a plain HTTP
  form. Credentials entered there are sent unencrypted over that access point,
  so provision the device somewhere you trust.
- **METAR data** is fetched from aviationweather.gov over HTTPS. The device
  exposes no network services once it has joined a network.

## Supply-Chain Controls

Dependencies of the host workspace are checked by `cargo deny` (advisories,
licences, sources) on every pull request and by a weekly `cargo audit` run.
Renovate proposes dependency and tool updates; tools are pinned in `mise.toml`.
