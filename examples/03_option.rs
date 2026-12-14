//! Slide 06: `?` works on `Option` too.
//!
//! `Some` gives the value. `None` makes the function return `None` early.
//! No conversion happens, because `None` carries no error to convert.
//!
//! Run: cargo run --example 03_option

fn first_line(text: &str) -> Option<&str> {
    let line = text.lines().next()?;
    Some(line.trim())
}

fn main() {
    let found = first_line("  8080  \n9090");
    println!("two lines:  {found:?}");
    assert_eq!(found, Some("8080"));

    // `next()` returns `None`, so `?` returns `None` before `trim` runs.
    let nothing = first_line("");
    println!("empty text: {nothing:?}");
    assert_eq!(nothing, None);
}
