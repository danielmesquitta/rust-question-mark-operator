//! Slide 02: what `?` expands to.
//!
//! This is `read_port` from example 01 with both `?` written by hand.
//! `Ok` gives the value. `Err` returns early, after `From::from` converts
//! the error. The results are the same as in example 01.
//!
//! The real expansion uses the unstable `Try` trait. For `Result`, it does
//! what this `match` does.
//!
//! Run: cargo run --example 02_expanded_match

use std::fs;

use question_mark::{ConfigError, data, report};

fn read_port(path: &str) -> Result<u16, ConfigError> {
    let text = match fs::read_to_string(path) {
        Ok(value) => value,
        Err(e) => return Err(From::from(e)),
    };
    let port = match text.trim().parse() {
        Ok(value) => value,
        Err(e) => return Err(From::from(e)),
    };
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
