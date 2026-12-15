//! Sea codes and the daily sea: short codes that name a starting sea, so players can share
//! one and everyone who types it in starts from the same seafloor, vents and founders.
//!
//! A sea is fully set by its seed, its starting branch and its map size (see [`Sim::new`]),
//! given the same game data. A code packs those three, plus a format version and a checksum,
//! into 12 Crockford base32 characters, shown as `XXXX-XXXX-XXXX`.
//!
//! Bit layout, most significant first (60 bits):
//!
//! ```text
//! version 4 | start 3 | size 2 | seed 40 | check 11
//! ```
//!
//! The checksum catches almost every typo. Codes made by a newer game (a higher version)
//! are refused with [`CodeError::Newer`]. Bump [`CODE_VERSION`] whenever world generation
//! changes, so an old code never quietly makes a different sea.
//!
//! The daily sea needs no server: its seed, branch and size come from the UTC date alone.
//!
//! [`Sim::new`]: crate::Sim::new

use crate::Start;

/// The code format, and the world generation it stands for.
pub const CODE_VERSION: u8 = 1;

/// The map sizes a code can hold (zones per side), by index.
pub const CODE_SIZES: [usize; 4] = [24, 48, 96, 128];

/// The map size of the daily sea: medium, so it plays well on any computer.
pub const DAILY_SIZE: usize = 48;

/// Seeds are 40 bits, so they fit in a code. Seeds made from the clock (seconds since 1970)
/// fit until the year 36812.
pub const SEED_MASK: u64 = (1 << 40) - 1;

/// The branches a daily sea starts on, in turn. Whale fall is left out: it has to be unlocked.
pub const DAILY_STARTS: [Start; 6] = [
    Start::Vents,
    Start::OpenOcean,
    Start::Kelp,
    Start::Seeps,
    Start::Reef,
    Start::Polar,
];

/// Crockford's base32 alphabet: no I, L, O or U, so codes read aloud and typed by hand stay
/// unambiguous.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Every start, by the index a code stores (3 bits, so room for one more). Only add to the
/// end: reordering would change what every code means.
const STARTS: [Start; 7] = [
    Start::Vents,
    Start::Seeps,
    Start::OpenOcean,
    Start::Kelp,
    Start::Reef,
    Start::WhaleFall,
    Start::Polar,
];

/// A sea that can be shared: the same code always starts the same sea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeaCode {
    pub start: Start,
    /// Zones per side, one of [`CODE_SIZES`].
    pub size: usize,
    /// 40-bit seed (see [`SEED_MASK`]).
    pub seed: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CodeError {
    #[error("a sea code has 12 letters and digits")]
    Length,
    #[error("a sea code uses only the letters and digits 0-9 and A-Z")]
    Character,
    #[error("this sea code has a typo")]
    Checksum,
    #[error("this sea code was made by a newer version of the game")]
    Newer,
    #[error("this is not a sea code")]
    Invalid,
}

impl SeaCode {
    /// The code for a sea, or `None` if its map size or seed can't be put in a code.
    pub fn new(start: Start, size: usize, seed: u64) -> Option<SeaCode> {
        (CODE_SIZES.contains(&size) && seed <= SEED_MASK).then_some(SeaCode { start, size, seed })
    }

    /// The sea everyone gets on a given UTC day (days since 1970-01-01).
    pub fn daily(day: i64) -> SeaCode {
        let start = DAILY_STARTS[day.rem_euclid(DAILY_STARTS.len() as i64) as usize];
        // A fixed salt, so the daily seed isn't simply the date.
        let seed = splitmix64(day as u64 ^ 0x5EA_C0DE_D0D0_5EA5) & SEED_MASK;
        SeaCode {
            start,
            size: DAILY_SIZE,
            seed,
        }
    }

    /// The code as typed and shared: `XXXX-XXXX-XXXX`.
    pub fn encode(&self) -> String {
        let start = STARTS.iter().position(|s| *s == self.start).unwrap_or(0) as u64;
        let size = CODE_SIZES.iter().position(|s| *s == self.size).unwrap_or(1) as u64;
        let body =
            ((CODE_VERSION as u64) << 45) | (start << 42) | (size << 40) | (self.seed & SEED_MASK);
        let bits = (body << 11) | check(body);
        let mut out = String::with_capacity(14);
        for i in 0..12 {
            if i > 0 && i % 4 == 0 {
                out.push('-');
            }
            let v = (bits >> (55 - 5 * i)) & 31;
            out.push(ALPHABET[v as usize] as char);
        }
        out
    }

    /// Read a typed code. Case, spaces and dashes don't matter, and O, I and L read as 0, 1
    /// and 1, as Crockford base32 allows.
    pub fn decode(text: &str) -> Result<SeaCode, CodeError> {
        let mut bits: u64 = 0;
        let mut n = 0;
        for c in text.chars() {
            if c == '-' || c.is_whitespace() {
                continue;
            }
            let v = digit(c).ok_or(CodeError::Character)?;
            n += 1;
            if n > 12 {
                return Err(CodeError::Length);
            }
            bits = (bits << 5) | v as u64;
        }
        if n != 12 {
            return Err(CodeError::Length);
        }
        let body = bits >> 11;
        if bits & 0x7FF != check(body) {
            return Err(CodeError::Checksum);
        }
        let version = (body >> 45) as u8;
        if version > CODE_VERSION {
            return Err(CodeError::Newer);
        }
        if version == 0 {
            return Err(CodeError::Invalid);
        }
        let start = *STARTS
            .get(((body >> 42) & 7) as usize)
            .ok_or(CodeError::Invalid)?;
        let size = CODE_SIZES[((body >> 40) & 3) as usize];
        Ok(SeaCode {
            start,
            size,
            seed: body & SEED_MASK,
        })
    }
}

/// Days since 1970-01-01 for a UTC time in seconds since the epoch.
pub fn day_of(unix_secs: i64) -> i64 {
    unix_secs.div_euclid(86_400)
}

/// The calendar date (year, month, day) of a day number (days since 1970-01-01).
pub fn date_of(day: i64) -> (i32, u32, u32) {
    // Howard Hinnant's civil_from_days.
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = (yoe + era * 400 + i64::from(m <= 2)) as i32;
    (y, m, d)
}

/// The day number (days since 1970-01-01) of a calendar date.
pub fn day_from_date(y: i32, m: u32, d: u32) -> i64 {
    // Howard Hinnant's days_from_civil.
    let (y, m, d) = (y as i64 - i64::from(m <= 2), m as i64, d as i64);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// "2026-12-14": how a day is written everywhere in the game, in every language.
pub fn date_label(day: i64) -> String {
    let (y, m, d) = date_of(day);
    format!("{y:04}-{m:02}-{d:02}")
}

fn digit(c: char) -> Option<u8> {
    let c = match c.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        c => c,
    };
    ALPHABET
        .iter()
        .position(|a| *a as char == c)
        .map(|p| p as u8)
}

/// An 11-bit check of the 49-bit body.
fn check(body: u64) -> u64 {
    splitmix64(body ^ 0xC0DE) & 0x7FF
}

fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for (i, start) in STARTS.iter().enumerate() {
            for size in CODE_SIZES {
                for seed in [0, 1, 1_765_000_000, SEED_MASK, 0xAB_CDEF_0123 + i as u64] {
                    let c = SeaCode::new(*start, size, seed).unwrap();
                    let s = c.encode();
                    assert_eq!(s.len(), 14, "{s}");
                    assert_eq!(SeaCode::decode(&s), Ok(c), "{s}");
                    assert_eq!(SeaCode::decode(&s.to_lowercase().replace('-', " ")), Ok(c));
                }
            }
        }
    }

    #[test]
    fn typos_are_caught() {
        let c = SeaCode::new(Start::Reef, 96, 1_765_700_000)
            .unwrap()
            .encode();
        let mut caught = 0;
        let mut tried = 0;
        for (i, ch) in c.char_indices().filter(|(_, ch)| *ch != '-') {
            for a in ALPHABET.iter().map(|a| *a as char).filter(|a| *a != ch) {
                let mut typo = c.clone();
                typo.replace_range(i..i + 1, &a.to_string());
                tried += 1;
                if SeaCode::decode(&typo).is_err() {
                    caught += 1;
                }
            }
        }
        // An 11-bit check misses about 1 in 2048 random changes.
        assert!(caught * 100 >= tried * 99, "{caught}/{tried}");
        assert_eq!(SeaCode::decode("ABCD"), Err(CodeError::Length));
        assert_eq!(SeaCode::decode("ABCD-EFGH-JKMU"), Err(CodeError::Character));
    }

    #[test]
    fn newer_codes_are_refused() {
        let body: u64 = ((CODE_VERSION as u64 + 1) << 45) | (1 << 40) | 12345;
        let bits = (body << 11) | check(body);
        let s: String = (0..12)
            .map(|i| ALPHABET[((bits >> (55 - 5 * i)) & 31) as usize] as char)
            .collect();
        assert_eq!(SeaCode::decode(&s), Err(CodeError::Newer));
    }

    #[test]
    fn crockford_lookalikes() {
        let c = SeaCode::new(Start::Kelp, 48, 0x10_0000_0001).unwrap();
        let s = c.encode().replace('0', "o").replace('1', "l");
        assert_eq!(SeaCode::decode(&s), Ok(c));
    }

    #[test]
    fn daily_rotates_and_is_stable() {
        let day = day_of(1_765_670_400); // 2025-12-14 00:00 UTC
        assert_eq!(date_label(day), "2025-12-14");
        assert_eq!(date_label(0), "1970-01-01");
        assert_eq!(date_label(day_of(1_709_164_800)), "2024-02-29");
        for d in [-1000, 0, 59, 60, 20_000, day] {
            let (y, m, dd) = date_of(d);
            assert_eq!(day_from_date(y, m, dd), d);
        }
        let a = SeaCode::daily(day);
        assert_eq!(a, SeaCode::daily(day));
        assert_eq!(a.size, DAILY_SIZE);
        let starts: Vec<Start> = (0..DAILY_STARTS.len() as i64)
            .map(|d| SeaCode::daily(day + d).start)
            .collect();
        for s in DAILY_STARTS {
            assert!(starts.contains(&s));
        }
        assert_ne!(SeaCode::daily(day).seed, SeaCode::daily(day + 1).seed);
        assert_eq!(SeaCode::decode(&a.encode()), Ok(a));
    }
}
