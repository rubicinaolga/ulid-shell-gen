use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::random::Rng;

pub const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
pub const ENCODED_LEN: usize = 26;
const MAX_FIRST_DIGIT: u8 = 7;
const TIMESTAMP_MASK: u64 = 0x0000_FFFF_FFFF_FFFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ulid {
    bytes: [u8; 16],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UlidError {
    BadLength(usize),
    BadCharacter(char),
    TooLarge,
    ClockBeforeEpoch,
}

impl fmt::Display for UlidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UlidError::BadLength(len) => {
                write!(f, "expected {ENCODED_LEN} characters, got {len}")
            }
            UlidError::BadCharacter(c) => write!(f, "not a base32 character: {c}"),
            UlidError::TooLarge => write!(f, "value does not fit in 128 bits"),
            UlidError::ClockBeforeEpoch => write!(f, "system clock is before the unix epoch"),
        }
    }
}

impl std::error::Error for UlidError {}

fn decode_char(c: char) -> Option<u8> {
    let upper = c.to_ascii_uppercase();
    ALPHABET
        .iter()
        .position(|&b| b as char == upper)
        .map(|slot| slot as u8)
}

pub fn now_ms() -> Result<u64, UlidError> {
    let span = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| UlidError::ClockBeforeEpoch)?;
    Ok(span.as_millis() as u64)
}

impl Ulid {
    pub fn from_bytes(bytes: [u8; 16]) -> Self {
        Ulid { bytes }
    }

    pub fn as_bytes(&self) -> &[u8; 16] {
        &self.bytes
    }

    pub fn from_parts(timestamp_ms: u64, randomness: u128) -> Self {
        let stamp = timestamp_ms & TIMESTAMP_MASK;
        let mut bytes = [0u8; 16];
        for index in 0..6 {
            bytes[index] = (stamp >> (8 * (5 - index))) as u8;
        }
        let random_bytes = randomness.to_be_bytes();
        bytes[6..16].copy_from_slice(&random_bytes[6..16]);
        Ulid { bytes }
    }

    pub fn from_now(rng: &mut Rng) -> Result<Self, UlidError> {
        let stamp = now_ms()?;
        Ok(Ulid::from_parts(stamp, rng.next_u128()))
    }

    pub fn timestamp_ms(&self) -> u64 {
        let mut value: u64 = 0;
        for index in 0..6 {
            value = (value << 8) | self.bytes[index] as u64;
        }
        value
    }

    pub fn encode(&self) -> String {
        let mut value: u128 = 0;
        for byte in self.bytes {
            value = (value << 8) | byte as u128;
        }
        let mut out = [0u8; ENCODED_LEN];
        for slot in (0..ENCODED_LEN).rev() {
            out[slot] = ALPHABET[(value & 31) as usize];
            value >>= 5;
        }
        String::from_utf8(out.to_vec()).expect("alphabet is ascii")
    }

    pub fn parse(text: &str) -> Result<Self, UlidError> {
        let chars: Vec<char> = text.chars().collect();
        if chars.len() != ENCODED_LEN {
            return Err(UlidError::BadLength(chars.len()));
        }
        let mut value: u128 = 0;
        for (index, c) in chars.iter().enumerate() {
            let digit = decode_char(*c).ok_or(UlidError::BadCharacter(*c))?;
            if index == 0 && digit > MAX_FIRST_DIGIT {
                return Err(UlidError::TooLarge);
            }
            value = value.checked_mul(32).ok_or(UlidError::TooLarge)?;
            value = value.checked_add(digit as u128).ok_or(UlidError::TooLarge)?;
        }
        Ok(Ulid {
            bytes: value.to_be_bytes(),
        })
    }
}

impl fmt::Display for Ulid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.encode())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Ulid {
        Ulid::from_parts(1_723_512_345_678, 0x0123_4567_89AB_CDEF_0123)
    }

    #[test]
    fn encode_is_twenty_six_chars() {
        assert_eq!(sample().encode().len(), ENCODED_LEN);
    }

    #[test]
    fn round_trip_keeps_the_timestamp() {
        let text = sample().encode();
        let parsed = Ulid::parse(&text).expect("should parse");
        assert_eq!(parsed, sample());
        assert_eq!(parsed.timestamp_ms(), 1_723_512_345_678);
    }

    #[test]
    fn parse_accepts_lowercase() {
        let text = sample().encode().to_lowercase();
        assert_eq!(Ulid::parse(&text).expect("should parse"), sample());
    }

    #[test]
    fn parse_rejects_bad_length() {
        assert_eq!(Ulid::parse("01J8ZQ4T"), Err(UlidError::BadLength(8)));
    }

    #[test]
    fn parse_rejects_excluded_letters() {
        let text = "01J8ZQ4T7R6M2K9V3X5B8N0C1I";
        assert_eq!(Ulid::parse(text), Err(UlidError::BadCharacter('I')));
    }

    #[test]
    fn parse_rejects_overflow() {
        let text = "81J8ZQ4T7R6M2K9V3X5B8N0C1D";
        assert_eq!(Ulid::parse(text), Err(UlidError::TooLarge));
    }

    #[test]
    fn from_parts_sets_the_random_bits() {
        let ulid = Ulid::from_parts(42, 0xFF);
        assert_eq!(ulid.timestamp_ms(), 42);
        assert_eq!(ulid.as_bytes()[15], 0xFF);
    }
}
