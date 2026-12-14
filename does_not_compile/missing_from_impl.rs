// INTENTIONAL ERROR. This file must NOT compile. See slide 05.
//
// `ConfigError` has a `From` impl for `io::Error`, but none for
// `ParseIntError`. So the second `?` has no way to convert its error.
//
// Expected: error[E0277]: `?` couldn't convert the error to `ConfigError`
//
// See the error: rustc --edition 2024 does_not_compile/missing_from_impl.rs
// The fix: add the impl, as in src/lib.rs.

use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    Io(io::Error),
    Parse(ParseIntError),
}

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError::Io(e)
    }
}

fn read_port(path: &str) -> Result<u16, ConfigError> {
    let text = fs::read_to_string(path)?;
    let port = text.trim().parse()?;
    Ok(port)
}

fn main() {
    println!("{:?}", read_port("data/port.txt"));
}
