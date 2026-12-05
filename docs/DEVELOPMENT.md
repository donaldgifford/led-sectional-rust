# Development Guide

Set up a local machine to build, test, and flash the LED Sectional firmware onto an ESP32-C3.

## Prerequisites

### Hardware

- **ESP32-C3** development board (e.g., ESP32-C3-DevKitM-1, Seeed XIAO ESP32C3)
- **USB cable** (USB-C or micro-USB depending on your board)
- **WS2812B LED strip** connected to GPIO 2 (configurable in `cfg.toml`)

### System Dependencies

**macOS:**

```bash
brew install cmake ninja python3 libuv
```

**Linux (Debian/Ubuntu):**

```bash
sudo apt-get install -y git curl gcc cmake ninja-build python3 python3-venv libssl-dev pkg-config libuv1-dev
```

**Linux (Fedora):**

```bash
sudo dnf install -y git curl gcc cmake ninja-build python3 openssl-devel pkg-config libuv-devel
```

### Rust Toolchain

Install Rust via [rustup](https://rustup.rs/) if you haven't already:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

The project uses two Rust channels:

| Crate | Channel | Purpose |
|-------|---------|---------|
| Core library (`crates/led-sectional-core/`) | Stable (1.92+) | Host-side builds and tests |
| Firmware (`firmware/`) | Nightly (pinned date) | Required for `build-std` cross-compilation |

The firmware toolchain is the dated nightly named in `firmware/rust-toolchain.toml`. It is pinned because the newest nightlies cannot currently build `std` for ESP-IDF (see the comment in that file). Under mise, `cargo` always runs the pinned host toolchain and ignores that file, so the `just firmware-*` recipes select the firmware toolchain explicitly with `cargo +<channel>` and install it, with `rust-src`, on first use. To run cargo by hand in `firmware/`, do the same: `cargo +nightly-2026-10-01 build`.

### ESP32 Tools

The firmware build needs two tools, both installed by `mise install` (next section):

- **ldproxy** — Proxy linker that delegates to the ESP-IDF build system
- **espflash** — Flashes firmware binaries and opens a serial monitor

Without mise, install them with cargo. `espflash` 4.7.0 needs Rust 1.95 or newer to build:

```bash
cargo install ldproxy
cargo install espflash --locked
```

### mise and just

The project includes a `mise.toml` for managing tool versions. With [mise](https://mise.jdx.dev/):

```bash
mise install
```

This installs Rust 1.100 (for host builds), [just](https://just.systems/), and the tools the recipes call: cargo-nextest, cargo-deny, cargo-llvm-cov, taplo, and the YAML, Markdown and workflow linters.

Tasks run through `just`. Run it with no arguments to list every recipe:

```bash
just
```

Each recipe is a thin wrapper around the underlying command, which is shown beside it below if you prefer to run it directly.

## Project Structure

```text
led-sectional-rust/
├── Cargo.toml                  # Workspace root (core library only)
├── cfg.toml.example            # Example configuration file
├── crates/
│   └── led-sectional-core/     # Pure Rust library (host-testable)
│       └── src/
│           ├── config.rs       # TOML config parsing
│           ├── error.rs        # Error types (thiserror)
│           ├── led.rs          # LED state, colors, brightness, lightning
│           └── metar.rs        # METAR JSON parsing, URL building
├── firmware/                   # ESP32-C3 binary (NOT in workspace)
│   ├── .cargo/config.toml      # Cross-compilation target & flags
│   ├── rust-toolchain.toml     # Nightly toolchain
│   ├── sdkconfig.defaults      # ESP-IDF SDK configuration
│   ├── build.rs                # ESP-IDF build integration
│   └── src/
│       ├── main.rs             # Entry point, main loop
│       ├── wifi.rs             # WiFi STA + NVS credentials
│       ├── led_driver.rs       # WS2812B hardware driver
│       ├── metar_client.rs     # HTTPS METAR fetcher
│       └── provisioning.rs     # Captive portal (SoftAP + HTTP)
└── docs/
```

The core library is a workspace member and compiles on the host with stable Rust. The firmware crate lives outside the workspace and requires the ESP-IDF toolchain for cross-compilation.

## Building

### Core Library (Host)

From the repository root:

```bash
just build      # cargo build --workspace
just clippy     # cargo clippy --workspace --all-targets -- -D warnings
just test       # cargo nextest run --workspace
just fmt-check  # rustfmt (host and firmware) and taplo, check only
just fmt        # apply formatting
```

Two gates combine these:

```bash
just check  # fmt-check, clippy, test — quick pre-commit check
just ci     # everything CI runs, plus cargo-deny and the YAML/Markdown/workflow linters
```

### Firmware (ESP32-C3)

From the repository root:

```bash
# Build only (no flash)
just firmware-build

# Build release (smaller binary)
just firmware-build --release
```

The first build downloads and compiles ESP-IDF v5.3.3 automatically. This initial build is slow — subsequent builds are incremental and much faster.

## Flashing and Running

Connect your ESP32-C3 via USB, then:

```bash
# Build, flash, and open serial monitor
just firmware-run

# Or flash a release build
just firmware-run --release
```

This uses `espflash flash --monitor` as configured in `.cargo/config.toml`. The serial monitor displays log output (boot messages, WiFi status, METAR fetches).

Press `Ctrl+R` to reset the device, `Ctrl+C` to exit the monitor.

### Manual Flash

If you need more control:

```bash
# Build first
just firmware-build --release

# Flash with explicit port
cd firmware
espflash flash target/riscv32imc-esp-espidf/release/led-sectional-firmware --port /dev/ttyUSB0

# Open serial monitor separately
espflash monitor --port /dev/ttyUSB0
```

On macOS, the port is typically `/dev/cu.usbmodem*` or `/dev/cu.usbserial-*`. On Linux, it's usually `/dev/ttyUSB0` or `/dev/ttyACM0`.

## Configuration

Copy the example config and customize it:

```bash
cp cfg.toml.example cfg.toml
```

Edit `cfg.toml` to match your setup:

```toml
[settings]
brightness = 20                # LED brightness (0-255)
request_interval_secs = 900    # METAR fetch interval in seconds (60-3600)
wind_threshold_kt = 25         # Wind speed for yellow indication (knots)
do_lightning = true             # Flash white for thunderstorm airports
do_winds = true                 # Show yellow for high-wind VFR
data_pin = 2                   # GPIO pin for WS2812B data line

[wifi]
# Uncomment for development (avoids captive portal each time)
# ssid = "YourNetworkName"
# password = "YourPassword"

# Map each LED position to an airport ICAO code or special code.
# Special codes: NULL (off), VFR, MVFR, IFR, LIFR, WVFR (legend colors), LTNG (lightning demo)

[[airports]]
code = "KSFO"

[[airports]]
code = "KLAX"

[[airports]]
code = "KJFK"
```

The firmware compiles its config in. `firmware/build.rs` uses `cfg.toml` at the repository root when it exists and falls back to `cfg.toml.example`; the build prints which one it embedded. `cfg.toml` is git-ignored, so it is safe to set WiFi credentials in `[wifi]` there and skip captive portal provisioning during development. Tracked configs for specific boards live in `maps/`.

### Checking the airport list against the wiring

Each `[[airports]]` entry is one pixel on the strand, in wiring order, and unused pixels need a `NULL` entry. To check the list against a real board:

```bash
just firmware-chase
```

This flashes a build that lights one LED at a time, white, and logs lines like `LED 6 -> KLNN` on the serial monitor. Watch which hole lights for each number and correct the list. Flash normally with `just firmware-run` afterwards.

## WiFi Provisioning

On first boot without WiFi credentials (no NVS entry and no `[wifi]` in config):

1. The device starts a WiFi access point named **LED-Sectional-Setup**
2. Connect to it from your phone or laptop
3. Open a browser to any URL — you'll be redirected to the setup form
4. Enter your WiFi SSID and password, then submit
5. Credentials are saved to NVS (flash storage) and the device reboots
6. On subsequent boots, stored credentials are used automatically

## Running Tests

Run a single test by name:

```bash
just test -E "'test(=metar::tests::parse_valid_json)'"
```

Run all tests in a module:

```bash
just test -E "'test(~config::tests)'"
```

Arguments after `just test` are passed to `cargo nextest run --workspace`. The filter needs both sets of quotes so the parentheses survive the recipe's shell.

## Troubleshooting

### `espflash` can't find the device

- Check that the USB cable supports data (not charge-only)
- On Linux, add your user to the `dialout` group: `sudo usermod -aG dialout $USER` (then log out and back in)
- On macOS, install the appropriate USB-to-UART driver if your board uses CP2102 or CH340

### First firmware build fails or hangs

The initial ESP-IDF download and compilation can take a while and needs internet access. If it fails:

- Check your internet connection
- Ensure Python 3 and venv are installed (ESP-IDF uses Python internally)
- Try cleaning and rebuilding: `just firmware-clean firmware-build`

### Stack overflow at runtime

If you see a stack overflow panic in the serial monitor, increase the stack size in `firmware/sdkconfig.defaults`:

```text
CONFIG_ESP_MAIN_TASK_STACK_SIZE=16384
```

Then do a clean rebuild: `just firmware-clean firmware-build`

### `ldproxy` not found

Run `mise install`, which provides it. If you are not using mise:

```bash
cargo install ldproxy
```

and make sure `~/.cargo/bin` is in your `PATH`.
