//! Slide 05: let the `thiserror` crate write the `From` impls.
//!
//! `#[from]` on a variant generates the same `From` impl that `src/lib.rs`
//! writes by hand. `#[error("...")]` generates `Display`.
//!
//! Run: cargo run --example 06_thiserror

use std::fs;
use std::io;
use std::num::ParseIntError;

use question_mark::{data, report};
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("cannot read the file: {0}")]
    Io(#[from] io::Error),
    #[error("not a port number: {0}")]
    Parse(#[from] ParseIntError),
}

fn read_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?;
    let port = text.trim().parse()?;
    Ok(port)
}

fn main() {
    let found = read_port(&data("port.txt"));
    report("port.txt", &found);
    assert!(matches!(found, Ok(8080)));

    let missing = read_port(&data("missing.txt"));
    report("missing.txt", &missing);
    assert!(matches!(missing, Err(ConfigError::Io(_))));

    let bad = read_port(&data("bad_port.txt"));
    report("bad_port.txt", &bad);
    assert!(matches!(bad, Err(ConfigError::Parse(_))));
}
