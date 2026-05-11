//! CRC-32 (IEEE 802.3) and Adler-32 checksum routines.
//!
//! Both hashes are computed incrementally, so a file can be streamed in fixed
//! size chunks instead of being loaded into memory in one piece.

use std::fmt;

/// Algorithm selector used by the command line interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Crc32,
    Adler32,
}

impl Algorithm {
    /// Match a user supplied name, ignoring case.
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "crc32" => Some(Algorithm::Crc32),
            "adler32" | "adler" => Some(Algorithm::Adler32),
            _ => None,
        }
    }

    /// Lower case name printed in the output line.
    pub fn as_str(self) -> &'static str {
        match self {
            Algorithm::Crc32 => "crc32",
            Algorithm::Adler32 => "adler32",
        }
    }
}

impl fmt::Display for Algorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

const CRC32_TABLE: [u32; 256] = build_crc32_table();

const fn build_crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 == 1 {
                0xEDB8_8320 ^ (value >> 1)
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

/// Streaming CRC-32 accumulator.
#[derive(Debug, Clone)]
pub struct Crc32 {
    state: u32,
}

impl Crc32 {
    pub fn new() -> Self {
        Crc32 { state: 0xFFFF_FFFF }
    }

    pub fn update(&mut self, data: &[u8]) {
        for byte in data {
            let index = ((self.state ^ u32::from(*byte)) & 0xFF) as usize;
            self.state = CRC32_TABLE[index] ^ (self.state >> 8);
        }
    }

    pub fn finish(self) -> u32 {
        self.state ^ 0xFFFF_FFFF
    }
}

/// Streaming Adler-32 accumulator.
#[derive(Debug, Clone)]
pub struct Adler32 {
    a: u32,
    b: u32,
}

impl Adler32 {
    pub fn new() -> Self {
        Adler32 { a: 1, b: 0 }
    }

    pub fn update(&mut self, data: &[u8]) {
        const MOD: u32 = 65_521;
        for chunk in data.chunks(5552) {
            for byte in chunk {
                self.a += u32::from(*byte);
                self.b += self.a;
            }
            self.a %= MOD;
            self.b %= MOD;
        }
    }

    pub fn finish(self) -> u32 {
        (self.b << 16) | self.a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digest(algorithm: Algorithm, data: &[u8]) -> u32 {
        match algorithm {
            Algorithm::Crc32 => {
                let mut state = Crc32::new();
                state.update(data);
                state.finish()
            }
            Algorithm::Adler32 => {
                let mut state = Adler32::new();
                state.update(data);
                state.finish()
            }
        }
    }

    #[test]
    fn crc32_matches_check_value() {
        assert_eq!(digest(Algorithm::Crc32, b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn adler32_matches_reference() {
        assert_eq!(digest(Algorithm::Adler32, b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn algorithm_names_are_case_insensitive() {
        assert_eq!(Algorithm::parse("CRC32"), Some(Algorithm::Crc32));
        assert_eq!(Algorithm::parse("adler"), Some(Algorithm::Adler32));
        assert_eq!(Algorithm::parse("md5"), None);
    }
}
