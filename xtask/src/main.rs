//! Keeps the Rust and CSS forms of the design tokens in step with `tokens.toml`.
//!
//! - `cargo xtask gen` writes `src/generated.rs` and `css/tokens.css`.
//! - `cargo xtask check` fails if either is out of date.
//!
//! Both refuse tokens that are malformed or break a contrast rule.

mod contrast;
mod emit;
mod tokens;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Turns the tokens into the text of one generated file.
type Writer = fn(&tokens::Tokens) -> String;

/// Each generated file and the function that writes it.
const OUTPUTS: [(&str, Writer); 2] = [
    ("src/generated.rs", emit::rust),
    ("css/tokens.css", emit::css),
];

fn main() -> ExitCode {
    let command = std::env::args().nth(1);
    let result = match command.as_deref() {
        Some("gen") => generate(),
        Some("check") => check(),
        _ => Err("usage: cargo xtask gen | check".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn generate() -> Result<(), String> {
    let tokens = load()?;
    for (path, write) in OUTPUTS {
        let path = root().join(path);
        fs::write(&path, write(&tokens)).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn check() -> Result<(), String> {
    let tokens = load()?;
    for (path, write) in OUTPUTS {
        let current = fs::read_to_string(root().join(path)).map_err(|e| format!("{path}: {e}"))?;
        if current != write(&tokens) {
            return Err(format!("{path} is out of date: run `cargo xtask gen`"));
        }
    }
    Ok(())
}

fn load() -> Result<tokens::Tokens, String> {
    let path = root().join("tokens.toml");
    let source = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let tokens = tokens::parse(&source)?;
    contrast::check(&tokens)?;
    Ok(tokens)
}

/// The repository root, one level above this crate.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}
