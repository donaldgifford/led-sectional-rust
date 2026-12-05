//! Core logic for the LED sectional aviation weather display.
//!
//! Hardware-independent pieces shared with the firmware: configuration
//! parsing, METAR report parsing, and LED colour state management.

/// TOML configuration parsing and validation.
pub mod config;
/// Error and result types used across the crate.
pub mod error;
/// LED colour buffer, brightness scaling, and lightning animation state.
pub mod led;
/// METAR report parsing and aviationweather.gov URL construction.
pub mod metar;
