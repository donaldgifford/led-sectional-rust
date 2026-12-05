# justfile — task runner for led-sectional-rust.
#
# Host recipes work on the workspace (led-sectional-core). Firmware recipes run
# inside firmware/, which is its own workspace root and cross-compiles for
# ESP32-C3 on nightly. Run `just` with no arguments to list recipes.

set shell := ["bash", "-eu", "-o", "pipefail", "-c"]
set dotenv-load := true

# The firmware toolchain channel, read from firmware/rust-toolchain.toml.
firmware_toolchain := `sed -n 's/^channel = "\(.*\)"$/\1/p' firmware/rust-toolchain.toml`

_default:
    @just --list --unsorted

# Build the host workspace
[group('build')]
build:
    cargo build --workspace

# Build the API docs, treating rustdoc warnings as errors
[group('build')]
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Remove host and firmware build artifacts
[group('build')]
clean:
    cargo clean
    cd firmware && cargo +{{ firmware_toolchain }} clean

# Format all Rust (host and firmware) and TOML
[group('format')]
fmt:
    cargo fmt --all
    cargo fmt --manifest-path firmware/Cargo.toml
    RUST_LOG=warn taplo fmt

# Verify Rust and TOML formatting without modifying anything
[group('format')]
fmt-check:
    cargo fmt --all -- --check
    cargo fmt --manifest-path firmware/Cargo.toml -- --check
    RUST_LOG=warn taplo fmt --check

# Lint the host workspace with clippy, warnings as errors
[group('lint')]
clippy:
    cargo clippy --workspace --all-targets -- -D warnings

# Check dependencies for advisories, licences, and sources
[group('lint')]
deny:
    cargo deny check

# Lint YAML files
[group('lint')]
lint-yaml:
    yamllint .

# Lint GitHub Actions workflows
[group('lint')]
lint-actions:
    actionlint

# Lint Markdown files
[group('lint')]
lint-md:
    markdownlint-cli2 "*.md" "docs/**/*.md"

# Run every linter
[group('lint')]
lint: clippy deny lint-yaml lint-actions lint-md

# Run the test suite with nextest; extra args are passed through
[group('test')]
test *args:
    cargo nextest run --workspace {{ args }}

# Run doctests (nextest does not run them)
[group('test')]
test-doc:
    cargo test --workspace --doc

# Generate an lcov coverage report at lcov.info
[group('test')]
coverage:
    cargo llvm-cov --workspace --lcov --output-path lcov.info

# mise pins the host toolchain for `cargo`, which overrides
# firmware/rust-toolchain.toml. The firmware recipes select the firmware
# toolchain explicitly with `cargo +<channel>` instead.

# Install the firmware toolchain and rust-src if they are missing
_firmware-toolchain:
    @rustup component list --toolchain {{ firmware_toolchain }} --installed 2>/dev/null | grep -q '^rust-src' \
        || rustup toolchain install {{ firmware_toolchain }} --component rust-src

# Build the ESP32-C3 firmware; extra args are passed through (e.g. --release)
[group('firmware')]
firmware-build *args: _firmware-toolchain
    cd firmware && cargo +{{ firmware_toolchain }} build {{ args }}

# Build, flash, and open the serial monitor; extra args are passed through
[group('firmware')]
firmware-run *args: _firmware-toolchain
    cd firmware && cargo +{{ firmware_toolchain }} run {{ args }}

# Flash a build that lights one LED at a time, to check the airport list against the wiring
[group('firmware')]
firmware-chase: _firmware-toolchain
    cd firmware && cargo +{{ firmware_toolchain }} run --features led-chase

# Remove firmware build artifacts, including the ESP-IDF build
[group('firmware')]
firmware-clean:
    cd firmware && cargo +{{ firmware_toolchain }} clean

# Print the changelog for unreleased commits
[group('release')]
changelog:
    git-cliff --unreleased

# Publish led-sectional-core to crates.io (needs CRATES_IO_TOKEN, e.g. in .env)
[group('release')]
publish:
    CARGO_REGISTRY_TOKEN="$CRATES_IO_TOKEN" cargo publish -p led-sectional-core

# Pre-commit gate: formatting, clippy, and tests
[group('gate')]
check: fmt-check clippy test
    @echo "✓ Pre-commit checks passed"

# Everything CI runs, plus the repo linters
[group('gate')]
ci: fmt-check lint test test-doc doc
    @echo "✓ CI checks passed"
