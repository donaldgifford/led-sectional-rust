use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    embuild::espidf::sysenv::output();
    embed_config();
}

/// Copy the config to compile in to `$OUT_DIR/cfg.toml`.
///
/// Uses `cfg.toml` at the repository root when it exists (git-ignored, for a
/// specific board), and falls back to `cfg.toml.example`.
fn embed_config() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let local = root.join("cfg.toml");
    let example = root.join("cfg.toml.example");

    // Re-run when either file changes, including when cfg.toml is created.
    println!("cargo:rerun-if-changed={}", local.display());
    println!("cargo:rerun-if-changed={}", example.display());

    let source = if local.exists() { local } else { example };
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is set by cargo")).join("cfg.toml");
    fs::copy(&source, &out).unwrap_or_else(|e| panic!("copying {}: {e}", source.display()));
    println!("cargo:warning=embedding config from {}", source.display());
}
