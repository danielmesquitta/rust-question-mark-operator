//! Slide 08: one type for any error.
//!
//! The standard library has a `From` impl that turns any error type into
//! `Box<dyn Error>`. So `?` converts both errors, and this file needs no
//! `From` impl and no `ConfigError`.
//!
//! The cost: the caller gets one opaque type. To learn what failed, it must
//! ask with `downcast_ref`.
//!
//! Run: cargo run --example 05_box_dyn_error

use std::error::Error;
use std::fs;
use std::io;
use std::num::ParseIntError;

use question_mark::{data, report};

fn read_port(path: &str) -> Result<u16, Box<dyn Error>> {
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
