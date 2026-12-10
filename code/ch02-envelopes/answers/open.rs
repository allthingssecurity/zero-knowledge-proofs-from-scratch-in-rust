//! Chapter 2, exercise 1, in Rust: which opening gives Victor's envelope?
//! Copy this file to code/mum/examples/open.rs and run, from `code`:
//!   cargo run -q --release --example open

use mum::commit::opens;

/// Hexadecimal text back to 32 bytes: two hex digits per byte.
fn unhex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

fn main() {
    // Copied from what `cargo run --example ch02_yourturn` prints.
    let envelope = unhex(
        "2d03a7082f6eb65d10a98be4466725393b9e171bfa92a016afed8911cfe0fb3c",
    );
    let openings = [
        (
            "db9c559891948d2378bc927ded35455daad71e75cde2b88e6280938ad5a104f2",
            "blue",
        ),
        (
            "caa69c1e0798ff49b9f5a07176645a03f3f8751c656739aecdf6c4e563d8e22d",
            "red",
        ),
        (
            "caa69c1e0798ff49b9f5a07176645a03f3f8751c656739aecdf6c4e563d8e22d",
            "blue",
        ),
    ];
    for (n, (salt, colour)) in openings.iter().enumerate() {
        let real = opens(&envelope, &unhex(salt), colour.as_bytes());
        let verdict = if real { "gives the envelope" } else { "no" };
        println!("opening {}: {colour:<4}  {verdict}", n + 1);
    }
}
