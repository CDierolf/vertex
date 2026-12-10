//! The exception's text and where the rules look for it (ADR-0011, X3,
//! item 1 of "What `forbid` and the check are").
//!
//! The text is the function the record gives under (a1), with the `//!`
//! line the reviewer of `192061e` asked for (I1), so that the crate is
//! documented. Any change to `tools/cli/xfsz/src/lib.rs` or to its
//! manifest, a comment or a line feed included, must be made here too, in a
//! reviewed change: that is what pins them. The manifest is pinned so that
//! it names no other file for Cargo to compile as the exception.

/// The one Rust source of the repository that may hold `unsafe`.
pub const EXCEPTION: &str = "tools/cli/xfsz/src/lib.rs";

/// Its manifest, the one whose lint table is not `[lints] workspace = true`.
pub const EXCEPTION_MANIFEST: &str = "tools/cli/xfsz/Cargo.toml";

/// The source of `main` of the `vertex` command.
pub const MAIN: &str = "tools/cli/src/main.rs";

/// The manifest that says which file is the `vertex` binary.
pub const COMMAND_MANIFEST: &str = "tools/cli/Cargo.toml";

/// The name of the binary whose `main` must begin with the call.
pub const BINARY: &str = "vertex";

/// The path of [`MAIN`] in [`COMMAND_MANIFEST`].
pub const BINARY_PATH: &str = "src/main.rs";

/// The statement `main` begins with, as tokens.
pub const CALL: [&str; 7] = [
    "vertex_xfsz",
    ":",
    ":",
    "ignore_file_size_signal",
    "(",
    ")",
    ";",
];

/// [`EXCEPTION`], byte for byte.
pub const PINNED: &str = r##"//! The one function of the workspace that may use `unsafe` (ADR-0011).

/// Ignores SIGXFSZ, as the Rust runtime ignores SIGPIPE before `main` (ADR-0011).
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[allow(unsafe_code)]
pub fn ignore_file_size_signal() {
    use std::ffi::c_int;
    /// SIGXFSZ on Linux x86-64.
    const SIGXFSZ: c_int = 25;
    /// `SIG_IGN`: the handler 1.
    const SIG_IGN: usize = 1;
    unsafe extern "C" {
        /// The C library's `signal`, which the standard library already links.
        fn signal(signum: c_int, handler: usize) -> usize;
    }
    // SAFETY: see "Why it is sound".
    let _ = unsafe { signal(SIGXFSZ, SIG_IGN) };
}

/// Elsewhere it does nothing: the constants above are Linux x86-64's.
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
pub fn ignore_file_size_signal() {}
"##;

/// [`EXCEPTION_MANIFEST`], byte for byte, so that it names no other source
/// than [`EXCEPTION`] for Cargo to compile (the reviewer of `6be7420`'s
/// R61-1). Any change to `tools/cli/xfsz/Cargo.toml` must be made here too.
pub const PINNED_MANIFEST: &str = r##"[package]
name = "vertex-xfsz"
description = "One call to the C library, to ignore SIGXFSZ, for the `vertex` command (ADR-0011)."
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true
publish.workspace = true

# The workspace's lints, except `unsafe_code`: the workspace forbids it, and
# this crate denies it so that its one function may allow it (ADR-0011). A
# table of the crate's own replaces the workspace's entirely, so the
# workspace's other lints are repeated here; a test compares the two.
[lints.rust]
unsafe_code = "deny"
missing_docs = "warn"

[lints.clippy]
cast_possible_truncation = "warn"
cast_possible_wrap = "warn"
cast_sign_loss = "warn"
dbg_macro = "warn"
todo = "warn"
unimplemented = "warn"
"##;
