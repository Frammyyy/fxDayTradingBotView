//! fxview program entry point. Kept thin on purpose: it calls into the
//! library (`src/lib.rs`), where the testable logic lives.

// The library crate is named after the package, `fxview`, so the binary
// uses it like any outside library: `fxview::banner()`.
fn main() {
    // `println!` is a macro: printf/print() with compile-time checked `{}`
    // placeholders.
    println!("{}", fxview::banner());
}
