//! Slide 08: `anyhow::Error` works the same way as `Box<dyn Error>`.
//!
//! `anyhow` has a `From` impl for any error type, so `?` converts both
//! errors. `anyhow::Result<u16>` is short for `Result<u16, anyhow::Error>`.
//!
//! Run: cargo run --example 07_anyhow

use std::fs;
use std::io;
use std::num::ParseIntError;

use question_mark::{data, report};

fn read_port(path: &str) -> anyhow::Result<u16> {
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
    assert!(missing.unwrap_err().downcast_ref::<io::Error>().is_some());

    let bad = read_port(&data("bad_port.txt"));
    report("bad_port.txt", &bad);
    assert!(bad.unwrap_err().downcast_ref::<ParseIntError>().is_some());
}
