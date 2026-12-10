//! veil: the TLS book's crypto library, vendored for this book. Only the
//! four modules mum needs are kept (NOTE.md): SHA-256, big numbers, random
//! bytes from the OS and the constant-time compare.

pub mod bignum;
pub mod ct;
pub mod random;
pub mod sha256;

/// The library's version (the TLS book's veil 0.12.0).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
