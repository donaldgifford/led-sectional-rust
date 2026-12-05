use thiserror::Error;

/// Errors returned by this crate.
#[derive(Debug, Error)]
pub enum Error {
    /// The configuration TOML could not be parsed.
    #[error("config parse error: {0}")]
    ConfigParse(#[from] toml::de::Error),

    /// The METAR JSON response could not be parsed.
    #[error("JSON parse error: {0}")]
    JsonParse(#[from] serde_json::Error),

    /// An LED index was outside the configured strip.
    #[allow(missing_docs)] // fields are described by the error message
    #[error("LED index {index} out of bounds (num_leds: {num_leds})")]
    LedIndexOutOfBounds { index: usize, num_leds: usize },
}

/// Result type whose error is this crate's [`enum@Error`].
pub type Result<T> = std::result::Result<T, Error>;
