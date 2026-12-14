//! Slide 07: an `Option` inside a function that returns `Result`.
//!
//! `?` cannot turn `None` into a `ConfigError`. `ok_or` turns the `Option`
//! into a `Result` first, so `?` has an error to return.
//!
//! The version without `ok_or` is in `does_not_compile/option_in_result.rs`.
//!
//! Run: cargo run --example 04_option_in_result

use std::fs;

use question_mark::{ConfigError, data, report};

fn first_line(text: &str) -> Option<&str> {
    let line = text.lines().next()?;
    Some(line.trim())
}

fn read_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?;
    let line = first_line(&text).ok_or(ConfigError::Empty)?;
    let port = line.parse()?;
    Ok(port)
}

fn main() {
    let found = read_port(&data("port.txt"));
    report("port.txt", &found);
    assert!(matches!(found, Ok(8080)));

    // `first_line` returns `None`, and `ok_or` turns it into `Err(Empty)`.
    let empty = read_port(&data("empty.txt"));
    report("empty.txt", &empty);
    assert!(matches!(empty, Err(ConfigError::Empty)));
}
