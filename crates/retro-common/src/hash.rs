//! CRC32 / SHA-1 helpers.

use sha1::{Digest, Sha1};
use std::io::Read;
use std::path::Path;

pub fn crc32(data: &[u8]) -> u32 {
    crc32fast::hash(data)
}

pub fn sha1_hex(data: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(data);
    hex(&h.finalize())
}

/// Stream a file through CRC32 and SHA-1 (1 MiB chunks).
pub fn file_hashes(path: &Path) -> std::io::Result<(u32, String)> {
    let mut f = std::fs::File::open(path)?;
    let mut crc = crc32fast::Hasher::new();
    let mut sha = Sha1::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        crc.update(&buf[..n]);
        sha.update(&buf[..n]);
    }
    Ok((crc.finalize(), hex(&sha.finalize())))
}

pub fn file_sha1(path: &Path) -> std::io::Result<String> {
    file_hashes(path).map(|(_, s)| s)
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_vectors() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }
}
