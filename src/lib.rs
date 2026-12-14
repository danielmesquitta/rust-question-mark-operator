//! Shared code for the examples: the `ConfigError` type from slide 04.
//!
//! The `?` operator calls `From::from` on an error before it returns it.
//! The two `From` impls below are what makes `?` work in the examples.

use std::error::Error;
use std::fmt;
use std::io;
use std::num::ParseIntError;

/// Everything that can fail when we read a port number from a file.
#[derive(Debug)]
pub enum ConfigError {
    /// The file could not be read.
    Io(io::Error),
    /// The text is not a valid port number.
    Parse(ParseIntError),
    /// The file has no lines.
    Empty,
}

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError::Io(e)
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::Parse(e)
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "cannot read the file: {e}"),
            ConfigError::Parse(e) => write!(f, "not a port number: {e}"),
            ConfigError::Empty => write!(f, "the file is empty"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::Io(e) => Some(e),
            ConfigError::Parse(e) => Some(e),
            ConfigError::Empty => None,
        }
    }
}

/// Returns the full path of a sample file in the `data/` folder.
///
/// `data/missing.txt` does not exist on purpose.
pub fn data(name: &str) -> String {
    format!("{}/data/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// Prints the result of reading one file.
pub fn report<T: fmt::Display, E: fmt::Display>(file: &str, result: &Result<T, E>) {
    match result {
        Ok(value) => println!("{file:<13} Ok:  {value}"),
        Err(e) => println!("{file:<13} Err: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn io_error_becomes_the_io_variant() {
        let source = io::Error::new(io::ErrorKind::NotFound, "no file");
        let converted: ConfigError = From::from(source);
        assert!(matches!(converted, ConfigError::Io(_)));
    }

    #[test]
    fn parse_error_becomes_the_parse_variant() {
        let source = "80a".parse::<u16>().unwrap_err();
        let converted: ConfigError = source.into();
        assert!(matches!(converted, ConfigError::Parse(_)));
    }

    #[test]
    fn each_variant_keeps_its_cause() {
        let io = ConfigError::Io(io::Error::other("disk"));
        assert!(io.source().is_some());
        assert!(ConfigError::Empty.source().is_none());
    }
}
