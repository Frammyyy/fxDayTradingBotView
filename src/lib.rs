//! fxview library: all the real logic lives here, so tests can call it
//! directly. `main.rs` stays a thin entry point.
//!
//! (`//!` comments document the whole file/module; `///` documents the item
//! right below it. Both show up in `cargo doc`, like Python docstrings.)

/// The program's version, read from `Cargo.toml` at compile time.
///
/// `env!` is a macro (the `!` marks a macro call) that the compiler expands
/// into a string literal, so there is exactly one place the version is written.
/// `&'static str` is a borrowed, read-only string that lives for the whole
/// program, like a `const char*` to a string literal in C++.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Returns the line `fxview <version>` that the program prints on startup.
///
/// Returns an owned `String` (heap-allocated, like `std::string`) because
/// `format!` builds a new string at run time.
pub fn banner() -> String {
    format!("fxview {VERSION}")
}

// `#[cfg(test)]` means "only compile this module when running `cargo test`",
// so tests never end up in the real program. Like a pytest file, but it can
// live next to the code it tests and see its private items.
#[cfg(test)]
mod tests {
    // Bring everything from the parent module (this file) into scope.
    use super::*;

    #[test]
    fn banner_is_name_space_version() {
        assert_eq!(banner(), format!("fxview {}", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn version_is_not_empty_and_looks_like_semver() {
        // Three dot-separated numbers, e.g. "0.1.0".
        let parts: Vec<&str> = VERSION.split('.').collect();
        assert_eq!(parts.len(), 3, "expected MAJOR.MINOR.PATCH, got {VERSION}");
        for part in parts {
            assert!(
                part.parse::<u32>().is_ok(),
                "version part {part:?} is not a number"
            );
        }
    }
}
