//! Slides 01, 03 and 04: one function, two error types.
//!
//! `read_to_string` fails with `io::Error`. `parse` fails with `ParseIntError`.
//! `read_port` returns `ConfigError`. Each `?` converts the error with
//! `From::from`. The two `From` impls are in `src/lib.rs`.
//!
//! Run: cargo run --example 01_two_errors

use std::fs;

use question_mark::{ConfigError, data, report};

fn read_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?;
    let port = text.trim().parse()?;
    Ok(port)
}

fn main() {
    let found = read_port(&data("port.txt"));
    report("port.txt", &found);
    assert!(matches!(found, Ok(8080)));

    // The first `?` returns early. `io::Error` becomes `ConfigError::Io`.
    let missing = read_port(&data("missing.txt"));
    report("missing.txt", &missing);
    assert!(matches!(missing, Err(ConfigError::Io(_))));

    // The second `?` returns early. `ParseIntError` becomes `ConfigError::Parse`.
    let bad = read_port(&data("bad_port.txt"));
    report("bad_port.txt", &bad);
    assert!(matches!(bad, Err(ConfigError::Parse(_))));
}
