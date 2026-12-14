# What Rust's `?` operator really does

[![CI](https://github.com/danielmesquitta/rust-question-mark-operator/actions/workflows/ci.yml/badge.svg)](https://github.com/danielmesquitta/rust-question-mark-operator/actions/workflows/ci.yml)

Runnable examples for a carousel post by Daniel Mesquita about Rust's `?` operator.

The `?` operator does two things when it finds an error:

1. It returns early from the function.
2. Before it returns, it converts the error with `From::from`.

Step 2 is easy to miss. It explains how one function can call code that fails with
`io::Error` and code that fails with `ParseIntError`, and still return one error type.

## Requirements

- Rust 1.85 or later (the code uses edition 2024). Tested with Rust 1.100.1.
- `make`, only if you want to run all checks with one command.

## Run an example

```sh
git clone https://github.com/danielmesquitta/rust-question-mark-operator.git
cd rust-question-mark-operator
cargo run --example 01_two_errors
```

Expected output:

```text
port.txt      Ok:  8080
missing.txt   Err: cannot read the file: No such file or directory (os error 2)
bad_port.txt  Err: not a port number: invalid digit found in string
```

The exact text of the operating system error can differ on Windows.

Each example also checks its own results with `assert!`. If a result is wrong, the
example stops with a panic.

## The examples

Every example reads a port number from a small file in [`data/`](data). The file
`data/missing.txt` does not exist on purpose.

| Example | Slide | What it shows |
| --- | --- | --- |
| [`01_two_errors`](examples/01_two_errors.rs) | 01, 03, 04 | One function uses `?` on two error types and returns `ConfigError`. |
| [`02_expanded_match`](examples/02_expanded_match.rs) | 02 | The same function with each `?` written as a `match`. |
| [`03_option`](examples/03_option.rs) | 06 | `?` on an `Option`: `None` returns early, with no conversion. |
| [`04_option_in_result`](examples/04_option_in_result.rs) | 07 | `ok_or` turns an `Option` into a `Result`, so `?` works in a function that returns `Result`. |
| [`05_box_dyn_error`](examples/05_box_dyn_error.rs) | 08 | `Box<dyn Error>` accepts any error, with no `From` impl from you. |
| [`06_thiserror`](examples/06_thiserror.rs) | 05 | The `thiserror` crate generates the `From` impls with `#[from]`. |
| [`07_anyhow`](examples/07_anyhow.rs) | 08 | `anyhow::Error` accepts any error, like `Box<dyn Error>`. |

Run any of them with `cargo run --example <name>`.

The `ConfigError` type and its two `From` impls (slide 04) are in
[`src/lib.rs`](src/lib.rs). Examples 01, 02 and 04 use them.

## Intentional errors

The two files in [`does_not_compile/`](does_not_compile) contain a compile error on
purpose. The error is the lesson. Cargo does not build this folder, so the rest of the
project compiles.

| File | Slide | Why it fails | Expected error |
| --- | --- | --- | --- |
| [`missing_from_impl.rs`](does_not_compile/missing_from_impl.rs) | 05 | `ConfigError` has no `From<ParseIntError>` impl, so `?` cannot convert the error. | `E0277` |
| [`option_in_result.rs`](does_not_compile/option_in_result.rs) | 07 | `?` is used on an `Option` in a function that returns `Result`. | `E0277` |

To see an error yourself:

```sh
rustc --edition 2024 does_not_compile/missing_from_impl.rs
```

The compiler names the missing impl:

```text
error[E0277]: `?` couldn't convert the error to `ConfigError`
...
the trait `From<ParseIntError>` is not implemented for `ConfigError`
```

The test [`tests/does_not_compile.rs`](tests/does_not_compile.rs) compiles both files and
passes only if each one fails with its expected error.

## Check everything

```sh
make check
```

This command checks the formatting, runs Clippy, runs the tests and runs every example.
CI runs the same command on each push.

Without `make`, run the steps yourself:

```sh
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --example 01_two_errors   # repeat for each example
```

## Sources

- [The Rust Reference: the try propagation expression](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-try-propagation-expression)
- [The Rust Book: the `?` operator shortcut](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#the--operator-shortcut)
- [`From<E>` for `Box<dyn Error>`](https://doc.rust-lang.org/std/boxed/struct.Box.html#impl-From%3CE%3E-for-Box%3Cdyn+Error%3E)
- [`thiserror`](https://docs.rs/thiserror) and [`anyhow`](https://docs.rs/anyhow)

## License

[MIT](LICENSE)
