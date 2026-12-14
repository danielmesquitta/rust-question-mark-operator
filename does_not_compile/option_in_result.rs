// INTENTIONAL ERROR. This file must NOT compile. See slide 07.
//
// `first_line` returns an `Option`, but `read_port` returns a `Result`.
// `?` cannot turn `None` into a `ConfigError`.
//
// Expected: error[E0277]: the `?` operator can only be used on `Result`s,
// not `Option`s, in a function that returns `Result`
//
// See the error: rustc --edition 2024 does_not_compile/option_in_result.rs
// The fix: `.ok_or(ConfigError::Empty)?`, as in examples/04_option_in_result.rs.

use std::fs;
use std::io;

#[derive(Debug)]
enum ConfigError {
    Io(io::Error),
    Empty,
}

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError::Io(e)
    }
}

fn first_line(text: &str) -> Option<&str> {
    let line = text.lines().next()?;
    Some(line.trim())
}

fn read_port(path: &str) -> Result<String, ConfigError> {
    let text = fs::read_to_string(path)?;
    let line = first_line(&text)?;
    Ok(line.to_string())
}

fn main() {
    println!("{:?}", read_port("data/port.txt"));
}
