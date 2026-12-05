//! Reversible byte scrambling for the update token built into release builds.
//! Shared by `build.rs` (which scrambles) and [`crate::update`] (which
//! unscrambles). It keeps the token from being a plain string in the binary,
//! which `strings` and secret scanners would pick up; it is not encryption, so
//! the token it holds must only ever be able to read release downloads.

const KEY: &[u8] = b"RetroHub:updates\x9c\x41\x07\xe3\x5a\x21\xc8\x13";

/// Scramble or unscramble (the same operation).
pub fn scramble(data: &[u8]) -> Vec<u8> {
    data.iter().enumerate().map(|(i, b)| b ^ KEY[i % KEY.len()] ^ (i as u8).wrapping_mul(31)).collect()
}
