//! OS-random-backed bit string generation.

use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::fmt;
use zeroize::Zeroize;

pub const MAX_BIT_LENGTH: usize = 1_048_576;

/// Output encoding for generated bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Hex,
    Base64,
    Binary,
}

/// A generated bit string. Unused low bits in the final byte are always zero.
#[derive(Clone, PartialEq, Eq)]
pub struct BitString {
    bytes: Vec<u8>,
    bit_len: usize,
}

impl Drop for BitString {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

impl fmt::Debug for BitString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BitString")
            .field("bit_len", &self.bit_len)
            .finish_non_exhaustive()
    }
}

impl BitString {
    /// Returns the exact requested number of bits.
    pub fn bit_len(&self) -> usize {
        self.bit_len
    }

    /// Returns the byte representation. The final byte is zero-padded at the
    /// least-significant end when `bit_len` is not byte-aligned.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Encodes the generated data.
    ///
    /// HEX and Base64 represent the padded byte sequence. Binary represents
    /// exactly `bit_len` bits and omits padding.
    pub fn format(&self, output: OutputFormat) -> String {
        match output {
            OutputFormat::Hex => {
                const HEX: &[u8; 16] = b"0123456789abcdef";
                let mut result = String::with_capacity(self.bytes.len() * 2);
                for byte in &self.bytes {
                    result.push(HEX[(byte >> 4) as usize] as char);
                    result.push(HEX[(byte & 0x0f) as usize] as char);
                }
                result
            }
            OutputFormat::Base64 => STANDARD.encode(&self.bytes),
            OutputFormat::Binary => {
                let mut result = String::with_capacity(self.bit_len);
                for (index, byte) in self.bytes.iter().enumerate() {
                    let bits_here = if index + 1 == self.bytes.len() && self.bit_len % 8 != 0 {
                        self.bit_len % 8
                    } else {
                        8
                    };
                    for shift in (8 - bits_here..8).rev() {
                        result.push(if (byte >> shift) & 1 == 1 { '1' } else { '0' });
                    }
                }
                result
            }
        }
    }
}

/// Errors returned by bit generation.
#[derive(Debug)]
pub enum BitForgeError {
    InvalidBitLength,
    EntropyUnavailable(getrandom::Error),
}

impl fmt::Display for BitForgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBitLength => write!(
                f,
                "bit length must be between 1 and {MAX_BIT_LENGTH}"
            ),
            Self::EntropyUnavailable(error) => {
                write!(f, "operating-system random source failed: {error}")
            }
        }
    }
}

impl std::error::Error for BitForgeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::EntropyUnavailable(error) => Some(error),
            Self::InvalidBitLength => None,
        }
    }
}

/// Generates a bit string using the operating system's random source.
///
/// No custom pseudo-random generator is implemented. Invalid lengths are
/// rejected before allocation.
pub fn generate(bit_len: usize) -> Result<BitString, BitForgeError> {
    if bit_len == 0 || bit_len > MAX_BIT_LENGTH {
        return Err(BitForgeError::InvalidBitLength);
    }

    // Avoid `bit_len + 7`, which could overflow for arbitrary usize input.
    let byte_len = bit_len / 8 + usize::from(bit_len % 8 != 0);
    let mut bytes = vec![0_u8; byte_len];

    getrandom::fill(&mut bytes).map_err(BitForgeError::EntropyUnavailable)?;

    let remainder = bit_len % 8;
    if remainder != 0 {
        // Keep the requested high-order bits and clear unused low-order bits.
        let mask = 0xff_u8 << (8 - remainder);
        if let Some(last) = bytes.last_mut() {
            *last &= mask;
        }
    }

    Ok(BitString { bytes, bit_len })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_and_oversized_lengths() {
        assert!(matches!(generate(0), Err(BitForgeError::InvalidBitLength)));
        assert!(matches!(
            generate(MAX_BIT_LENGTH + 1),
            Err(BitForgeError::InvalidBitLength)
        ));
        assert!(matches!(
            generate(usize::MAX),
            Err(BitForgeError::InvalidBitLength)
        ));
    }

    #[test]
    fn generates_exact_byte_aligned_length() {
        let value = generate(16).expect("OS random source should be available in tests");
        assert_eq!(value.bit_len(), 16);
        assert_eq!(value.as_bytes().len(), 2);
        assert_eq!(value.format(OutputFormat::Binary).len(), 16);
        assert_eq!(value.format(OutputFormat::Hex).len(), 4);
    }

    #[test]
    fn binary_output_has_exact_length_for_partial_byte() {
        let value = generate(13).expect("OS random source should be available in tests");
        assert_eq!(value.bit_len(), 13);
        assert_eq!(value.as_bytes().len(), 2);
        assert_eq!(value.format(OutputFormat::Binary).len(), 13);
    }

    #[test]
    fn unused_low_bits_are_zero() {
        for bit_len in 1..8 {
            let value = generate(bit_len).expect("OS random source should be available in tests");
            let unused = 8 - bit_len;
            let mask = (1_u8 << unused) - 1;
            assert_eq!(value.as_bytes()[0] & mask, 0);
        }
    }

    #[test]
    fn encodings_are_lowercase_hex_and_valid_base64_shape() {
        let value = generate(24).expect("OS random source should be available in tests");
        let hex = value.format(OutputFormat::Hex);
        assert_eq!(hex.len(), 6);
        assert!(hex.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase()));
        let encoded = value.format(OutputFormat::Base64);
        assert_eq!(base64::engine::general_purpose::STANDARD.decode(encoded).unwrap().len(), 3);
    }

    #[test]
    fn debug_does_not_expose_random_material() {
        let value = generate(64).expect("OS random source should be available in tests");
        let debug = format!("{value:?}");
        assert!(debug.contains("bit_len"));
        assert!(!debug.contains(&value.format(OutputFormat::Hex)));
    }
}
