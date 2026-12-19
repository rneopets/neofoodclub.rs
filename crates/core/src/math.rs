use rand::RngExt;
pub use rustc_hash::FxHashMap;
use rustc_hash::FxHashMap as HashMap;

use crate::chance::Chance;
use crate::error::NfcError;

pub const BET_AMOUNT_MIN: u32 = 1;

/// The largest bet amount that an amounts hash can represent.
///
/// Bets of any amount are valid (a single bet can go up to `1_000_000 / odds`, which is
/// as much as 500,000), and every calculation in this crate uses the real amount. Only the
/// amounts hash is limited: `bet_amounts_to_amounts_hash` encodes each amount in three
/// base-52 characters, and a code only exists for "no amount" and for amounts
/// `1..=BET_AMOUNT_HASH_MAX`. Larger amounts have no code, so hashing one returns an
/// error instead of silently producing a different amount.
pub const BET_AMOUNT_HASH_MAX: u32 = 70_303;

/// Offset of the amounts-hash codec: encoded value = amount + `AMOUNTS_HASH_BASE`, where
/// "no amount" encodes as 0 + `AMOUNTS_HASH_BASE`. Three base-52 characters hold 52^3 =
/// 140,608 codes, so `BET_AMOUNT_HASH_MAX + AMOUNTS_HASH_BASE` is the last valid code.
const AMOUNTS_HASH_BASE: u32 = BET_AMOUNT_HASH_MAX + 1;

// WARNING: the literal integers in this file switches between hex and binary willy-nilly, mostly for readability.

// each arena, as if they were full. this is impossible to actually do.
// BIT_MASKS[i] will accept pirates from arena i and only them. BIT_MASKS[4] == 0b1111, BIT_MASKS[3] == 0b11110000, etc...
pub const BIT_MASKS: [u32; 5] = [0xF0000, 0xF000, 0xF00, 0xF0, 0xF];

// Turns one bet index (0 to 4, as stored in a bet's `[u8; 5]`) into the bits it accepts in an
// arena. Index 0 means "no pirate picked in this arena", which for a bet means any pirate is
// accepted, so it maps to all 20 bits (0xFFFFF = 0b11111111111111111111). Indexes 1 to 4 map to
// that pirate's slot across every arena; callers mask the result down to one arena with BIT_MASKS.
// Used by `build_payout_regions` to turn each bet into a region.
const ACCEPT_MASK_BY_INDEX: [u32; 5] = [0xFFFFF, 0x88888, 0x44444, 0x22222, 0x11111];

// Base-5 place weights for the five arena nibbles of a decoded bet, most significant
// first. Used by `binary_to_table_index` to turn [a, b, c, d, e] into a flat table index.
const BASE5_WEIGHTS: [usize; 5] = [625, 125, 25, 5, 1];

/// Returns the single bit for one pirate: the pirate at `index` (1 to 4) in `arena` (0 to 4).
/// An `index` of 0 means no pirate is picked, and returns 0.
/// ```
/// let bin = neofoodclub::math::pirate_bit(3, 2);
/// assert_eq!(bin, 0x200);
/// ```
#[inline]
pub fn pirate_bit(index: u8, arena: u8) -> u32 {
    // `index` is a 1-based pirate slot (0 = "no pirate", 1..=4 = the four pirates).
    // An out-of-range index would silently land in a neighboring arena, so fail fast.
    debug_assert!(index <= 4, "pirate_bit index out of range: {index}");
    // An arena of 5 or more would alias into a lower arena through the `& 31` shift mask.
    debug_assert!(arena < 5, "pirate_bit arena out of range: {arena}");
    let mask = (index != 0) as u32 * u32::MAX;
    let shift = (index.wrapping_sub(1) as u32 + arena as u32 * 4) & 31;
    (0x80000u32 >> shift) & mask
}

/// Combines one pirate index per arena into a single bet binary (inverse of
/// [`binary_to_indices`]). Each index is 0 (no pick) or 1 to 4.
/// ```
/// let bin = neofoodclub::math::indices_to_binary([0, 1, 2, 3, 4]);
/// assert_eq!(bin, 0x08421);
/// ```
#[inline]
pub fn indices_to_binary(bets_indices: [u8; 5]) -> u32 {
    pirate_bit(bets_indices[0], 0)
        | pirate_bit(bets_indices[1], 1)
        | pirate_bit(bets_indices[2], 2)
        | pirate_bit(bets_indices[3], 3)
        | pirate_bit(bets_indices[4], 4)
}

/// ```
/// let bin = neofoodclub::math::random_full_pirates_binary();
/// assert_eq!(bin.count_ones(), 5);
/// ```
pub fn random_full_pirates_binary() -> u32 {
    let mut rng = rand::rng();

    indices_to_binary([
        rng.random_range(1..=4),
        rng.random_range(1..=4),
        rng.random_range(1..=4),
        rng.random_range(1..=4),
        rng.random_range(1..=4),
    ])
}

// Maps a 4-bit arena nibble to its pirate index.
// Semantics: 0 => 0, otherwise => 4 - trailing_zeros(nibble)
const NIBBLE_TO_INDEX: [u8; 16] = [0, 4, 3, 4, 2, 4, 3, 4, 1, 4, 3, 4, 2, 4, 3, 4];

/// ```
/// let indices = neofoodclub::math::binary_to_indices(1);
/// assert_eq!(indices, [0, 0, 0, 0, 4]);
/// ```
#[inline]
pub fn binary_to_indices(binary: u32) -> [u8; 5] {
    // Only the low 20 bits (five arena nibbles) are decoded; higher bits are ignored.
    debug_assert_eq!(
        binary >> 20,
        0,
        "binary_to_indices called with bits above bit 20 set"
    );
    [
        NIBBLE_TO_INDEX[((binary >> 16) & 0xF) as usize],
        NIBBLE_TO_INDEX[((binary >> 12) & 0xF) as usize],
        NIBBLE_TO_INDEX[((binary >> 8) & 0xF) as usize],
        NIBBLE_TO_INDEX[((binary >> 4) & 0xF) as usize],
        NIBBLE_TO_INDEX[(binary & 0xF) as usize],
    ]
}

/// Returns the index of `binary` in the [`RoundTables`] vecs.
///
/// The vecs are built by iterating arenas in a fixed nested order (0..5 each),
/// so the position is determined by base-5 arithmetic on the decoded pirate indices.
/// `binary` must be a valid non-zero bet binary: binary 0 has no place in the
/// tables (no bet picks nothing in every arena), and this function is only
/// meant for non-zero bet binaries. A zero binary panics in all build profiles.
#[inline]
pub fn binary_to_table_index(binary: u32) -> usize {
    // A zero binary decodes to all-zero pirate indices, and the trailing `- 1`
    // below would then be invalid (usize). Valid bet binaries are always non-zero.
    debug_assert_ne!(binary, 0, "binary_to_table_index called with a zero binary");
    let base5: usize = binary_to_indices(binary)
        .iter()
        .zip(BASE5_WEIGHTS)
        .map(|(&index, weight)| index as usize * weight)
        .sum();
    // checked_sub keeps the panic in release builds too, instead of wrapping
    // to usize::MAX and failing far from here.
    base5
        .checked_sub(1)
        .expect("binary_to_table_index called with a zero binary")
}

#[inline]
pub fn bets_hash_check(bets_hash: &str) -> Result<(), NfcError> {
    if !bets_hash
        .as_bytes()
        .iter()
        .all(|&b| matches!(b, b'a'..=b'y'))
    {
        return Err(NfcError::BetsHash(format!(
            "Invalid bet hash '{}'. Must contain only characters a-y.",
            bets_hash
        )));
    }
    Ok(())
}

#[inline]
pub fn amounts_hash_check(amounts_hash: &str) -> Result<(), NfcError> {
    if !amounts_hash.len().is_multiple_of(3) {
        return Err(NfcError::AmountsHash(format!(
            "Invalid amounts hash '{}'. Length must be a multiple of 3.",
            amounts_hash
        )));
    }

    if !amounts_hash
        .as_bytes()
        .iter()
        .all(|&b| b.is_ascii_alphabetic())
    {
        return Err(NfcError::AmountsHash(format!(
            "Invalid amounts hash '{}'. Must contain only characters a-z and A-Z.",
            amounts_hash
        )));
    }

    Ok(())
}

/// Decodes a validated bets hash into bet indices in a single pass.
///
/// Each hash char encodes two pirate indices (base 5, so `e / 5` and `e % 5`), and every
/// 5 decoded values form one bet `[u8; 5]`. Due to the way this algorithm works, there could be
/// resulting chunks that are entirely all 0, so they are filtered out. Good examples:
/// "faa" -> [[1, 0, 0, 0, 0,], [0]]
/// "faafaafaafaafaafaa" -> [[1, 0, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 1, 0, 0], [0, 0, 0, 1, 0], [0, 0, 0, 0, 1], [0, 0, 0, 0, 0], [1, 0, 0, 0, 0]]
/// --------------------------------------------------------------------------------------------------------------^ note the array containing all zeros
///
/// A hash with an odd number of chars leaves a partial final chunk, which is zero-padded and
/// kept only if non-zero (matching the old padded-then-filtered pipeline exactly).
///
/// Assumes `bets_hash_check` has already validated the input.
fn bets_hash_to_bet_indices_unchecked(bets_hash: &str) -> Vec<[u8; 5]> {
    // Each char yields 2 values and chunks hold 5, so at most (len * 2).div_ceil(5) bets.
    let mut out = Vec::with_capacity((bets_hash.len() * 2).div_ceil(5));
    let mut chunk = [0u8; 5];
    let mut pos = 0;

    // Decode directly using integer division (avoids float conversion). Chunk
    // boundaries can fall mid-char (each char yields 2 values, chunks hold 5),
    // so flush after every value written.
    for byte in bets_hash.bytes() {
        let e = byte - b'a';

        chunk[pos] = e / 5;
        pos += 1;
        if pos == 5 {
            if chunk != [0; 5] {
                out.push(chunk);
            }
            chunk = [0; 5];
            pos = 0;
        }

        chunk[pos] = e % 5;
        pos += 1;
        if pos == 5 {
            if chunk != [0; 5] {
                out.push(chunk);
            }
            chunk = [0; 5];
            pos = 0;
        }
    }

    // Odd-length hash: the in-progress chunk is already zero-padded by construction.
    if pos > 0 && chunk != [0; 5] {
        out.push(chunk);
    }

    out
}

/// Returns the bet indices from a given bet hash.
/// ```
/// let bin = neofoodclub::math::bets_hash_to_bet_indices("").unwrap();
/// assert_eq!(bin, Vec::<[u8;5]>::new());
///
/// let bin = neofoodclub::math::bets_hash_to_bet_indices("f").unwrap();
/// assert_eq!(bin, [[1, 0, 0, 0, 0]]);
///
/// let bin = neofoodclub::math::bets_hash_to_bet_indices("faa").unwrap();
/// assert_eq!(bin, [[1, 0, 0, 0, 0]]);
///
/// let bin = neofoodclub::math::bets_hash_to_bet_indices("faafaafaafaafaafaa").unwrap();
/// assert_eq!(bin, [[1, 0, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 1, 0, 0], [0, 0, 0, 1, 0], [0, 0, 0, 0, 1], [1, 0, 0, 0, 0]]);
///
/// let bin = neofoodclub::math::bets_hash_to_bet_indices("jmbcoemycobmbhofmdcoamyck").unwrap();
/// assert_eq!(bin, [[1, 4, 2, 2, 0], [1, 0, 2, 2, 4], [0, 4, 2, 2, 4], [4, 0, 2, 2, 4], [0, 1, 2, 2, 0], [1, 1, 2, 2, 4], [1, 0, 2, 2, 0], [3, 0, 2, 2, 4], [0, 0, 2, 2, 4], [4, 0, 2, 2, 0]]);
/// ```
pub fn bets_hash_to_bet_indices(bets_hash: &str) -> Result<Vec<[u8; 5]>, NfcError> {
    bets_hash_check(bets_hash)?;
    Ok(bets_hash_to_bet_indices_unchecked(bets_hash))
}

/// Returns the amount of bets from a given bet hash.
/// ```
/// let count = neofoodclub::math::bets_hash_to_bet_count("faa").unwrap();
/// assert_eq!(count, 1);
///
/// let count = neofoodclub::math::bets_hash_to_bet_count("faafaafaafaafaafaa").unwrap();
/// assert_eq!(count, 6);
///
/// let count = neofoodclub::math::bets_hash_to_bet_count("jmbcoemycobmbhofmdcoamyck").unwrap();
/// assert_eq!(count, 10);
///
/// let count = neofoodclub::math::bets_hash_to_bet_count("dgpqsxgtqsigqqsngrqsegpvsdgfqqsgsqsdgk").unwrap();
/// assert_eq!(count, 15);
/// ```
pub fn bets_hash_to_bet_count(bets_hash: &str) -> Result<usize, NfcError> {
    bets_hash_check(bets_hash)?;

    // Counts non-zero chunks in a single pass without any intermediate allocation:
    // tracks the in-progress chunk in a fixed buffer, flushing it every 5 decoded
    // values. Same semantics as the old padded-then-filtered pipeline, including the
    // zero-padded partial chunk an odd-length hash leaves over.
    let mut count = 0;
    let mut chunk = [0u8; 5];
    let mut pos = 0;

    // Chunk boundaries can fall mid-char (each char yields 2 values, chunks hold
    // 5), so flush after every value written.
    for byte in bets_hash.bytes() {
        let e = byte - b'a';

        chunk[pos] = e / 5;
        pos += 1;
        if pos == 5 {
            count += (chunk != [0; 5]) as usize;
            chunk = [0; 5];
            pos = 0;
        }

        chunk[pos] = e % 5;
        pos += 1;
        if pos == 5 {
            count += (chunk != [0; 5]) as usize;
            chunk = [0; 5];
            pos = 0;
        }
    }

    if pos > 0 && chunk != [0; 5] {
        count += 1;
    }

    Ok(count)
}

// Maps a base-52 digit (0..=51) to its ASCII letter: 0..=25 -> 'a'..='z',
// 26..=51 -> 'A'..='Z'. Used by `bet_amounts_to_amounts_hash` to turn digits
// into characters without a per-digit branch.
const BASE52_CHARS: [u8; 52] = {
    let mut table = [0_u8; 52];
    let mut i = 0;
    while i < 26 {
        table[i] = b'a' + i as u8;
        i += 1;
    }
    let mut i = 26;
    while i < 52 {
        table[i] = b'A' + (i - 26) as u8;
        i += 1;
    }
    table
};

/// Returns the hash of the given bet amounts.
///
/// Returns an error if any amount is above [`BET_AMOUNT_HASH_MAX`], since the hash has no
/// way to represent it.
/// ```
/// let hash = neofoodclub::math::bet_amounts_to_amounts_hash(&vec![Some(50), Some(100), Some(150), Some(200), Some(250)]).unwrap();
/// assert_eq!(hash, "AaYAbWAcUAdSAeQ");
///
/// let hash = neofoodclub::math::bet_amounts_to_amounts_hash(&vec![None, Some(50), Some(100), Some(150), Some(200), Some(250)]).unwrap();
/// assert_eq!(hash, "AaaAaYAbWAcUAdSAeQ");
///
/// let hash = neofoodclub::math::bet_amounts_to_amounts_hash(&vec![None, None, None, None, None, None, None, None, None, None]).unwrap();
/// assert_eq!(hash, "AaaAaaAaaAaaAaaAaaAaaAaaAaaAaa");
///
/// let too_big = neofoodclub::math::bet_amounts_to_amounts_hash(&[Some(70304)]);
/// assert!(too_big.is_err());
/// ```
pub fn bet_amounts_to_amounts_hash(bet_amounts: &[Option<u32>]) -> Result<String, NfcError> {
    // Build the hash as a String in forward order. Every character is an ASCII
    // letter by construction, so `String::push` writes it directly with no
    // UTF-8 validation - no `unsafe` and no whole-buffer check needed.
    let mut result = String::with_capacity(bet_amounts.len() * 3);

    for &value in bet_amounts {
        if let Some(amount) = value {
            if amount > BET_AMOUNT_HASH_MAX {
                return Err(NfcError::BetAmount(format!(
                    "{amount} is above {BET_AMOUNT_HASH_MAX}, the largest amount an amounts hash can represent."
                )));
            }
        }

        let mut state = value.unwrap_or(0) + AMOUNTS_HASH_BASE;

        // base-52 digits, most significant first
        let mut digits = [0_u8; 3];
        for digit in digits.iter_mut().rev() {
            *digit = (state % 52) as u8;
            state /= 52;
        }

        for &digit in &digits {
            result.push(BASE52_CHARS[digit as usize] as char);
        }
    }

    Ok(result)
}

// Maps an ASCII byte to its base-52 digit: 'a'..='z' -> 0..=25, 'A'..='Z' ->
// 26..=51, anything else -> 52 (sentinel for "invalid"). `amounts_hash_check`
// runs first and rejects every non-[a-zA-Z] byte, so the sentinel is
// unreachable in checked callers; the debug_assert below stands in for the
// old `unreachable!()` arm, and non-ASCII bytes still trip a bounds panic.
const ASCII_TO_BASE52: [u32; 128] = {
    let mut table = [52_u32; 128];
    let mut i = 0;
    while i < 26 {
        table[b'a' as usize + i] = i as u32;
        table[b'A' as usize + i] = (26 + i) as u32;
        i += 1;
    }
    table
};

/// Returns the bet amounts from a given bet amounts hash.
/// Each element in the resulting vector is an Option, where None means that the bet amount is invalid.
/// "Invalid" here means below 1.
/// ```
/// let amounts = neofoodclub::math::amounts_hash_to_bet_amounts("AaYAbWAcUAdSAeQ").unwrap();
/// assert_eq!(amounts, vec![Some(50), Some(100), Some(150), Some(200), Some(250)]);
/// let amounts = neofoodclub::math::amounts_hash_to_bet_amounts("EmxCoKCoKCglDKUCYqEXkByWBpqzGO").unwrap();
/// assert_eq!(amounts, vec![Some(11463), Some(6172), Some(6172), Some(5731), Some(10030), Some(8024), Some(13374), Some(4000), Some(3500), None]);
/// ```
pub fn amounts_hash_to_bet_amounts(amounts_hash: &str) -> Result<Vec<Option<u32>>, NfcError> {
    amounts_hash_check(amounts_hash)?;

    #[inline]
    fn push_decoded(out: &mut Vec<Option<u32>>, value: u32) {
        let decoded = value.saturating_sub(AMOUNTS_HASH_BASE);
        out.push(if decoded >= BET_AMOUNT_MIN {
            Some(decoded)
        } else {
            None
        });
    }

    let bytes = amounts_hash.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 3);

    // validates and decodes, one 3-char group at a time. amounts_hash_check
    // guarantees the length is a multiple of 3, so every chunk is full.
    for chunk in bytes.chunks(3) {
        let mut value = 0_u32;
        for &b in chunk {
            let digit = ASCII_TO_BASE52[b as usize];
            debug_assert!(
                digit < 52,
                "amounts_hash_check ensures only ASCII [a-zA-Z] bytes"
            );
            value = value * 52 + digit;
        }
        push_decoded(&mut out, value);
    }

    Ok(out)
}

// Bit mask set by one decoded pirate index at one slot: BIT[slot][index] is
// the pirate_bit value for that (slot, index) pair, so a bet binary is the OR
// of five table lookups with no per-bit shifting. Index 0 (no pick) maps to 0.
const SLOT_INDEX_BITS: [[u32; 5]; 5] = {
    let mut table = [[0_u32; 5]; 5];
    let mut slot = 0;
    while slot < 5 {
        let mut index = 1;
        while index < 5 {
            table[slot][index] = 0x80000_u32 >> (index as u32 - 1 + slot as u32 * 4);
            index += 1;
        }
        slot += 1;
    }
    table
};

/// Decodes a validated bets hash straight to bet binaries in a single pass,
/// skipping the intermediate [`[u8; 5]`] vec. Same output as mapping
/// [`indices_to_binary`] over [`bets_hash_to_bet_indices_unchecked`]: zero
/// chunks (full or the zero-padded partial chunk an odd-length hash leaves)
/// are dropped. Assumes `bets_hash_check` has already validated the input.
fn bets_hash_to_bet_binaries_unchecked(bets_hash: &str) -> Vec<u32> {
    // Each char yields 2 values and chunks hold 5, so at most (len * 2).div_ceil(5) bets.
    let mut out = Vec::with_capacity((bets_hash.len() * 2).div_ceil(5));
    let mut binary = 0_u32;
    let mut slot = 0_usize;

    for byte in bets_hash.bytes() {
        let e = (byte - b'a') as usize;

        binary |= SLOT_INDEX_BITS[slot][e / 5];
        slot += 1;
        if slot == 5 {
            if binary != 0 {
                out.push(binary);
            }
            binary = 0;
            slot = 0;
        }

        binary |= SLOT_INDEX_BITS[slot][e % 5];
        slot += 1;
        if slot == 5 {
            if binary != 0 {
                out.push(binary);
            }
            binary = 0;
            slot = 0;
        }
    }

    // Odd-length hash: the in-progress binary is already zero-padded by construction.
    if slot > 0 && binary != 0 {
        out.push(binary);
    }

    out
}

/// Returns the bet binaries from a given bet hash.
/// ```
/// let bins = neofoodclub::math::bets_hash_to_bet_binaries("faa").unwrap();
/// assert_eq!(bins, vec![0x80000]);
///
/// let bins = neofoodclub::math::bets_hash_to_bet_binaries("faafaafaafaafaafaa").unwrap();
/// assert_eq!(bins, vec![0x80000, 0x8000, 0x800, 0x80, 0x8, 0x80000]);
///
/// let bins = neofoodclub::math::bets_hash_to_bet_binaries("ltqvqwgimhqtvrnywrwvijwnn").unwrap();
/// assert_eq!(bins, vec![0x48212, 0x81828, 0x14888, 0x24484, 0x28211, 0x82442, 0x11142, 0x41418, 0x82811, 0x44242]);
///```
pub fn bets_hash_to_bet_binaries(bets_hash: &str) -> Result<Vec<u32>, NfcError> {
    bets_hash_check(bets_hash)?;
    Ok(bets_hash_to_bet_binaries_unchecked(bets_hash))
}

/// Returns the hash value from a given bet indices.
/// ```
/// let hash = neofoodclub::math::bet_indices_to_bets_hash(vec![[1, 0, 0, 0, 0]]);
/// assert_eq!(hash, "faa");
/// ```
pub fn bet_indices_to_bets_hash(bets_indices: Vec<[u8; 5]>) -> String {
    // Only indices 0 to 4 have a code; anything above encodes to a character past 'y',
    // producing an invalid bets hash.
    debug_assert!(
        bets_indices.iter().flatten().all(|&i| i <= 4),
        "bet_indices_to_bets_hash called with a pirate index above 4"
    );
    let len = bets_indices.len();

    // Manual pairwise encoding: every two consecutive indices become one char.
    // An odd total (only possible with an odd number of 5-index bets) zero-pads
    // the final value, matching the old chain(once(0)).tuples() pipeline.
    // 5 indices per bet, 2 indices per char: ceil(5 * len) chars, rounded up
    // for the odd-index zero-pad char.
    let mut result = String::with_capacity((len * 5).div_ceil(2));
    let mut pending: Option<u8> = None;
    for bet in bets_indices {
        for index in bet {
            match pending {
                Some(first) => {
                    result.push((b'a' + first * 5 + index) as char);
                    pending = None;
                }
                None => pending = Some(index),
            }
        }
    }
    if let Some(first) = pending {
        result.push((b'a' + first * 5) as char);
    }

    result
}

/// Returns the bets hash for a set of bet binaries, decoding each binary to
/// pirate indices on the fly. Same output as feeding
/// [`binary_to_indices`] of every binary to [`bet_indices_to_bets_hash`],
/// minus the intermediate indices vec.
pub(crate) fn bet_binaries_to_bets_hash(bins: &[u32]) -> String {
    // Same pairwise encoding as bet_indices_to_bets_hash: 5 indices per bet,
    // 2 indices per char, odd totals zero-padded by the pending carry.
    let mut result = String::with_capacity((bins.len() * 5).div_ceil(2));
    let mut pending: Option<u8> = None;
    for &bin in bins {
        for index in binary_to_indices(bin) {
            match pending {
                Some(first) => {
                    result.push((b'a' + first * 5 + index) as char);
                    pending = None;
                }
                None => pending = Some(index),
            }
        }
    }
    if let Some(first) = pending {
        result.push((b'a' + first * 5) as char);
    }

    result
}

/// Returns the bet binaries from bet indices.
/// ```
/// let bins = neofoodclub::math::bet_indices_to_bet_binaries(&[[1, 0, 0, 0, 0]]);
/// assert_eq!(bins, vec![0x80000]);
///
/// let bins = neofoodclub::math::bet_indices_to_bet_binaries(&[[1, 0, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 1, 0, 0], [0, 0, 0, 1, 0], [0, 0, 0, 0, 1], [1, 0, 0, 0, 0]]);
/// assert_eq!(bins, vec![0x80000, 0x8000, 0x800, 0x80, 0x8, 0x80000]);
/// ```
pub fn bet_indices_to_bet_binaries(bets_indices: &[[u8; 5]]) -> Vec<u32> {
    bets_indices
        .iter()
        .map(|&indices| indices_to_binary(indices))
        .collect()
}

/// True if every arena has at least one pirate set. A region where this is false cannot
/// contain any winning outcome, so it is dropped instead of tracked.
#[inline]
fn is_nonempty(binary: u32) -> bool {
    (binary & 0xF0000 != 0)
        && (binary & 0xF000 != 0)
        && (binary & 0xF00 != 0)
        && (binary & 0xF0 != 0)
        && (binary & 0xF != 0)
}

/// Precomputed per-arena nibble probability tables for `region_probability`.
///
/// `tables[x][nibble]` is the sum of `probabilities[x][y + 1]` over the pirate slots `y`
/// (0 to 3) whose bit is set in `nibble`, added in ascending `y` order - exactly the order
/// the per-slot mask loop used to add them. Slot `y` lives in nibble bit `3 - y`, so the
/// ascending-slot order is descending bit order; unset slots used to contribute `0.0`,
/// which is a no-op for non-negative probabilities, so skipping them stays bit-identical.
fn nibble_probability_tables(probabilities: &[[f64; 5]; 5]) -> [[f64; 16]; 5] {
    let mut tables = [[0.0f64; 16]; 5];
    for x in 0..5 {
        for (nibble, slot) in tables[x].iter_mut().enumerate() {
            let mut sum = 0.0;
            for y in 0..4 {
                if nibble & (1 << (3 - y)) != 0 {
                    sum += probabilities[x][y + 1];
                }
            }
            *slot = sum;
        }
    }
    tables
}

/// Probability that the winning outcome falls inside the region `binary`. For each arena it
/// looks up the precomputed [`nibble_probability_tables`] sum for that arena's nibble of
/// `binary`, then multiplies the arenas together (arenas are independent, in [`BIT_MASKS`]
/// order). `probabilities[arena][0]` never enters the tables.
#[inline]
fn region_probability(binary: u32, tables: &[[f64; 16]; 5]) -> f64 {
    let mut total_prob = 1.0;
    for x in 0..5 {
        // Arena x owns the nibble at bits (16 - 4x)..(19 - 4x), matching BIT_MASKS[x].
        total_prob *= tables[x][((binary >> (16 - 4 * x)) & 0xF) as usize];
    }
    total_prob
}

/// Splits the space of winning outcomes into disjoint regions and returns the total payout
/// (sum of bet odds) for each one as `(region mask, payout)` pairs, ordered by mask.
///
/// A region is a 20-bit mask like a bet: one nibble per arena, where a set bit means that
/// pirate is accepted. Regions never overlap, so every possible outcome lands in exactly one
/// of them. Starting from a single region covering everything, each bet carves out the part
/// of every region it overlaps. The overlap gets the bet's odds added, and whatever is left
/// over is split into new disjoint regions that keep the old payout.
///
/// Region masks are unique, so this vec can be collected into the `FxHashMap` the public
/// [`build_payout_regions`] returns without collisions.
///
/// Takes the bets and odds as generic iterators so callers whose data already lives in
/// one structure (e.g. [`crate::odds::Odds`], which stores `(pirate indices, odds)` pairs)
/// can stream it without materializing two intermediate vecs. The public entry points
/// ([`build_payout_regions`] and [`build_chances`]) keep their slice signatures and their
/// length-mismatch checks; `zip` here silently truncates on a mismatch, so any caller
/// with two independent sequences must validate lengths before calling.
fn build_payout_region_pairs<Bet, Odds>(bets: Bet, bet_odds: Odds) -> Vec<(u32, u32)>
where
    Bet: IntoIterator<Item = [u8; 5]>,
    Odds: IntoIterator<Item = u32>,
{
    // identical bets share a mask, so merge them and sum their odds: collect
    // (mask, odds) pairs, sort by mask, then fold adjacent equal masks together.
    // Masks are unique after the merge, so sorting by mask alone yields the same
    // ascending unique-mask sequence the old hashmap-collect-then-tuple-sort
    // produced; odds are u32 sums, which are order-independent.
    // The iterators every current caller passes are exact-size, so the hint
    // preserves the old `with_capacity(bets.len())` pre-allocation.
    let bets = bets.into_iter();
    let mut bet_masks: Vec<(u32, u32)> = Vec::with_capacity(bets.size_hint().0);
    for (bet, odds) in bets.zip(bet_odds) {
        let mask = bet.iter().zip(BIT_MASKS).fold(0, |acc, (&pirate, arena)| {
            acc | (ACCEPT_MASK_BY_INDEX[pirate as usize] & arena)
        });
        bet_masks.push((mask, odds));
    }
    bet_masks.sort_unstable_by_key(|&(mask, _)| mask);
    // fold runs of equal masks into the first element of each run (Vec::dedup_by
    // cannot sum the dropped element's odds into the kept one portably: its
    // predicate argument order and mutability have changed across rustc versions)
    if !bet_masks.is_empty() {
        let mut kept = 0usize;
        for read in 1..bet_masks.len() {
            if bet_masks[read].0 == bet_masks[kept].0 {
                bet_masks[kept].1 += bet_masks[read].1;
            } else {
                kept += 1;
                bet_masks[kept] = bet_masks[read];
            }
        }
        bet_masks.truncate(kept + 1);
    }

    // disjoint (region, payout) pairs; the first region accepts every pirate in every arena
    let mut regions: Vec<(u32, u32)> = vec![(0xFFFFF, 0)];
    let mut leftovers: Vec<(u32, u32)> = Vec::new();
    for (bet, odds) in bet_masks {
        leftovers.clear();
        for (region, payout) in regions.iter_mut() {
            let overlap = bet & *region;
            if !is_nonempty(overlap) {
                continue;
            }
            // Peel off what is outside the bet one arena at a time. After handling an arena,
            // `remaining` is narrowed to the bet's pirates there, so pieces split off in later
            // arenas can't overlap the ones already emitted. Once every arena is narrowed,
            // `remaining` equals `overlap`.
            let mut remaining = *region;
            for arena in BIT_MASKS {
                let outside = remaining & !(overlap & arena);
                if is_nonempty(outside) {
                    leftovers.push((outside, *payout));
                    remaining = (remaining & !arena) | (overlap & arena);
                }
            }
            *region = overlap;
            *payout += odds;
        }
        regions.extend_from_slice(&leftovers);
    }

    regions
}

/// Splits the space of winning outcomes into disjoint regions and returns the total payout
/// (sum of bet odds) for each one, keyed by the region's bitmask.
///
/// Returns an `FxHashMap` rather than a std `HashMap` so downstream consumers (including
/// the Python binding) can accept it directly: `pyo3`'s `HashMap<K, V, H>` conversions
/// are generic over the hasher, so no SipHash re-hash is needed. The internal odds/chance
/// hot path (`build_chances`) uses [`build_payout_region_pairs`] and skips the hashmap.
pub fn build_payout_regions(bets: &[[u8; 5]], bet_odds: &[u32]) -> HashMap<u32, u32> {
    // `zip` in the pairs core silently truncates on a length mismatch, dropping
    // bets or odds.
    debug_assert_eq!(
        bets.len(),
        bet_odds.len(),
        "bets and bet_odds length mismatch"
    );
    build_payout_region_pairs(bets.iter().copied(), bet_odds.iter().copied())
        .into_iter()
        .collect()
}

/// Per-bet lookup tables for a round, one entry for each of the 3124 possible bets (every
/// combination of pirates, 0 to 4 per arena, except all zeros). All vecs share the same index,
/// which is what [`binary_to_table_index`] computes from a bet binary.
#[derive(Debug, Clone)]
pub struct RoundTables {
    pub bins: Vec<u32>,
    pub probs: Vec<f64>,
    pub odds: Vec<u32>,
    pub ers: Vec<f64>,
    pub maxbets: Vec<u32>,
}

/// Builds [`RoundTables`] from each arena's win probabilities (`stds`) and pirate odds.
pub fn build_round_tables(stds: [[f64; 5]; 5], odds: [[u8; 5]; 5]) -> RoundTables {
    // `total_odds` is the product of five odds accumulated in u32, and unvalidated values
    // (e.g. 255s) overflow it; a zero odds would also panic on `div_ceil`. This range matches
    // the bounds `validate_odds_arena` in nfc.rs enforces on all in-repo callers.
    debug_assert!(
        odds.iter().flatten().all(|&o| (1..=13).contains(&o)),
        "build_round_tables called with an odds value outside 1..=13; \
         this prevents u32 overflow of the per-bet odds product and matches \
         validate_odds_arena"
    );
    let mut bins: Vec<u32> = Vec::with_capacity(3124);
    let mut probs: Vec<f64> = Vec::with_capacity(3124);
    let mut odds_vec: Vec<u32> = Vec::with_capacity(3124);
    let mut ers: Vec<f64> = Vec::with_capacity(3124);
    let mut maxbets: Vec<u32> = Vec::with_capacity(3124);

    // stds[arena][0] == 1.0 and odds[arena][0] == 1 by construction (validated on input),
    // so multiplying by index-0 values is always a no-op, no zero-checks needed.
    for a in 0..5usize {
        let prob_a = stds[0][a];
        let odds_a = odds[0][a] as u32;
        let bin_a = pirate_bit(a as u8, 0);
        for b in 0..5usize {
            let prob_ab = prob_a * stds[1][b];
            let odds_ab = odds_a * odds[1][b] as u32;
            let bin_ab = bin_a | pirate_bit(b as u8, 1);
            for c in 0..5usize {
                let prob_abc = prob_ab * stds[2][c];
                let odds_abc = odds_ab * odds[2][c] as u32;
                let bin_abc = bin_ab | pirate_bit(c as u8, 2);
                for d in 0..5usize {
                    let prob_abcd = prob_abc * stds[3][d];
                    let odds_abcd = odds_abc * odds[3][d] as u32;
                    let bin_abcd = bin_abc | pirate_bit(d as u8, 3);
                    for e in 0..5usize {
                        if a == 0 && b == 0 && c == 0 && d == 0 && e == 0 {
                            continue;
                        }
                        let total_probs = prob_abcd * stds[4][e];
                        let total_odds = odds_abcd * odds[4][e] as u32;
                        let total_bin = bin_abcd | pirate_bit(e as u8, 4);
                        let er = total_probs * total_odds as f64;
                        let maxbet = 1_000_000u32.div_ceil(total_odds);
                        bins.push(total_bin);
                        probs.push(total_probs);
                        odds_vec.push(total_odds);
                        ers.push(er);
                        maxbets.push(maxbet);
                    }
                }
            }
        }
    }

    RoundTables {
        bins,
        probs,
        odds: odds_vec,
        ers,
        maxbets,
    }
}

/// Builds the payout distribution for a set of bets: for each possible total payout (in odds,
/// not NP), the chance of hitting it, plus the cumulative and tail chances. Rows are sorted by
/// payout. `bets` are pirate indices per arena and `bet_odds` are each bet's odds.
pub fn build_chances(
    bets: &[[u8; 5]],
    bet_odds: &[u32],
    probabilities: [[f64; 5]; 5],
) -> Vec<Chance> {
    // `zip` in the pairs core silently truncates on a length mismatch, dropping
    // bets or odds.
    debug_assert_eq!(
        bets.len(),
        bet_odds.len(),
        "bets and bet_odds length mismatch"
    );
    build_chances_from_iter(
        bets.iter().copied(),
        bet_odds.iter().copied(),
        probabilities,
    )
}

/// [`build_chances`] over generic iterators, for callers whose bets and odds
/// already live in a single structure and can stream it without materializing
/// two intermediate vecs (see [`crate::odds::Odds::chances`]). Like the pairs
/// core below, `zip` silently truncates on a length mismatch; callers with two
/// independent sequences must validate lengths before calling.
pub(crate) fn build_chances_from_iter<Bet, Odds>(
    bets: Bet,
    bet_odds: Odds,
    probabilities: [[f64; 5]; 5],
) -> Vec<Chance>
where
    Bet: IntoIterator<Item = [u8; 5]>,
    Odds: IntoIterator<Item = u32>,
{
    let tables = nibble_probability_tables(&probabilities);
    // Per-region (payout, mask) packed into one u64 key - payout in the high 32 bits,
    // mask (unique per region) in the low bits - plus the region's probability. Region
    // masks are unique, so sorting on that single word is a deterministic total order:
    // equal payouts end up adjacent in ascending mask order and the run-length sums
    // below are deterministic. The old win_table hashmap accumulated each payout's
    // regions in hash order instead, so the f64 summation order per payout can differ
    // by a few ULPs (nothing in the test suites pins exact Chance floats; all
    // comparisons are epsilon- or range-based).
    let regions = build_payout_region_pairs(bets, bet_odds);
    let mut items: Vec<(u64, f64)> = Vec::with_capacity(regions.len());
    for &(mask, payout) in &regions {
        items.push((
            ((payout as u64) << 32) | mask as u64,
            region_probability(mask, &tables),
        ));
    }
    items.sort_unstable_by_key(|item| item.0);

    // run-length aggregation: one Chance row per distinct payout
    let mut chances: Vec<Chance> = Vec::with_capacity(items.len());
    let mut cumulative: f64 = 0.0;
    let mut i = 0;
    while i < items.len() {
        let value = (items[i].0 >> 32) as u32;
        let mut probability = 0.0;
        while i < items.len() && (items[i].0 >> 32) as u32 == value {
            probability += items[i].1;
            i += 1;
        }
        // tail is the probability mass beyond the previous row, i.e. 1 - cumulative
        // before this row is added. Deriving it from `cumulative` (a single
        // subtraction) keeps the tail and cumulative columns mutually consistent;
        // accumulating `tail -= value` separately let the two drift by a few ULPs.
        let tail = 1.0 - cumulative;
        cumulative += probability;
        chances.push(Chance {
            value,
            probability,
            cumulative,
            tail,
        });
    }
    chances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_hash_check_accepts_multiple_of_three_ascii_letters() {
        assert!(amounts_hash_check("").is_ok());
        assert!(amounts_hash_check("AaY").is_ok());
        assert!(amounts_hash_check("AaYAaY").is_ok());
        assert!(amounts_hash_check("abcDEF").is_ok());
    }

    #[test]
    fn amounts_hash_check_rejects_length_not_multiple_of_three() {
        let err = amounts_hash_check("Aa").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Invalid amounts hash: Invalid amounts hash 'Aa'. Length must be a multiple of 3."
        );
    }

    #[test]
    fn amounts_hash_check_rejects_non_alphabetic_characters() {
        let err = amounts_hash_check("Aa1").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Invalid amounts hash: Invalid amounts hash 'Aa1'. Must contain only characters a-z and A-Z."
        );
    }

    #[test]
    fn bets_hash_to_bet_indices_filters_zero_chunks() {
        // Chars decode to base-5 digit pairs; a complete chunk of all zeros is dropped.
        assert_eq!(
            bets_hash_to_bet_indices("aaaaa").unwrap(),
            Vec::<[u8; 5]>::new()
        );
        assert_eq!(
            bets_hash_to_bet_indices("faafaafaafaafaafaa").unwrap(),
            [
                [1, 0, 0, 0, 0],
                [0, 1, 0, 0, 0],
                [0, 0, 1, 0, 0],
                [0, 0, 0, 1, 0],
                [0, 0, 0, 0, 1],
                [1, 0, 0, 0, 0]
            ]
        );
    }

    #[test]
    fn bets_hash_to_bet_indices_keeps_nonzero_partial_chunk() {
        // An odd-length hash leaves a zero-padded partial chunk: kept when non-zero...
        assert_eq!(bets_hash_to_bet_indices("f").unwrap(), [[1, 0, 0, 0, 0]]);
        // ...and dropped when it decodes to all zeros.
        assert_eq!(bets_hash_to_bet_indices("faa").unwrap(), [[1, 0, 0, 0, 0]]);
        assert_eq!(bets_hash_to_bet_indices("").unwrap(), Vec::<[u8; 5]>::new());
    }

    #[test]
    fn bets_hash_to_bet_count_matches_decoded_chunk_count() {
        assert_eq!(bets_hash_to_bet_count("").unwrap(), 0);
        assert_eq!(bets_hash_to_bet_count("aaaaa").unwrap(), 0);
        // Odd-length hash with a non-zero partial chunk counts it...
        assert_eq!(bets_hash_to_bet_count("f").unwrap(), 1);
        // ...while a zero partial chunk does not.
        assert_eq!(bets_hash_to_bet_count("faa").unwrap(), 1);
        assert_eq!(bets_hash_to_bet_count("faafaafaafaafaafaa").unwrap(), 6);
        assert_eq!(
            bets_hash_to_bet_count("jmbcoemycobmbhofmdcoamyck").unwrap(),
            10
        );
    }

    #[test]
    fn bets_hash_to_bet_binaries_edge_cases() {
        // "aaaaa" completes two all-zero chunks - one mid-char, one at a char
        // end - so both flush sites exercise their skip-the-zero-chunk path.
        assert_eq!(
            bets_hash_to_bet_binaries("aaaaa").unwrap(),
            Vec::<u32>::new()
        );
        // Odd-length hashes leave a zero-padded in-progress chunk: kept when
        // non-zero...
        assert_eq!(bets_hash_to_bet_binaries("f").unwrap(), vec![0x80000]);
        assert_eq!(bets_hash_to_bet_binaries("faa").unwrap(), vec![0x80000]);

        // The binaries decoder must agree with the indices pipeline on every
        // shape above (including the empty hash and all-'a' padding cases).
        let hashes = [
            "",
            "a",
            "aa",
            "aaa",
            "aaaa",
            "aaaaa",
            "aaaaaa",
            "f",
            "faa",
            "jmbcoemycobmbhofmdcoamyck",
        ];
        for h in hashes {
            let via_binaries = bets_hash_to_bet_binaries(h).unwrap();
            let via_indices: Vec<u32> = bets_hash_to_bet_indices(h)
                .unwrap()
                .iter()
                .map(|&idx| indices_to_binary(idx))
                .collect();
            assert_eq!(via_binaries, via_indices, "hash {h}");
        }
    }

    #[test]
    fn bet_amounts_to_amounts_hash_encodes_none_amounts() {
        // None encodes as the "no amount" code; the doctests pin longer inputs,
        // this exercises the None branch as a unit test.
        assert_eq!(
            bet_amounts_to_amounts_hash(&[None, Some(50)]).unwrap(),
            "AaaAaY"
        );
    }

    /// Brute-force oracle: for every one of the 4^5 winning outcomes, the payout is the sum of
    /// the odds of every bet that accepts it. Each outcome must land in exactly one region, and
    /// that region's payout must match.
    fn assert_matches_brute_force(bets: &[[u8; 5]], bet_odds: &[u32]) {
        let regions = build_payout_regions(bets, bet_odds);
        for outcome in 0..4u32.pow(5) {
            let winners: [u8; 5] = std::array::from_fn(|a| ((outcome >> (2 * a)) & 3) as u8 + 1);
            let outcome_bin = indices_to_binary(winners);
            let expected: u32 = bets
                .iter()
                .zip(bet_odds)
                .filter(|(bet, _)| bet.iter().zip(&winners).all(|(&b, &w)| b == 0 || b == w))
                .map(|(_, &odds)| odds)
                .sum();

            let mut hits = regions.iter().filter(|(&region, _)| {
                is_nonempty(region & outcome_bin) && region & outcome_bin == outcome_bin
            });
            let (_, &payout) = hits.next().expect("outcome not covered by any region");
            assert!(hits.next().is_none(), "outcome covered by multiple regions");
            assert_eq!(payout, expected, "outcome {winners:?}");
        }
    }

    #[test]
    #[should_panic]
    fn pirate_bit_panics_on_arena_above_4() {
        pirate_bit(1, 5);
    }

    #[test]
    fn pirate_bit_accepts_arena_4() {
        assert_eq!(pirate_bit(1, 4), 0x8);
    }

    #[test]
    #[should_panic]
    fn binary_to_indices_panics_above_20_bits() {
        binary_to_indices(1 << 20);
    }

    #[test]
    fn binary_to_indices_accepts_20_bit_binary() {
        assert_eq!(binary_to_indices(0xFFFFF), [4, 4, 4, 4, 4]);
    }

    #[test]
    #[should_panic(expected = "zero binary")]
    fn binary_to_table_index_panics_on_zero_binary() {
        binary_to_table_index(0);
    }

    #[test]
    #[should_panic]
    fn bet_indices_to_bets_hash_panics_on_pirate_index_above_4() {
        bet_indices_to_bets_hash(vec![[5, 0, 0, 0, 0]]);
    }

    #[test]
    #[should_panic]
    fn build_payout_regions_panics_on_length_mismatch() {
        build_payout_regions(&[[1, 0, 0, 0, 0]], &[]);
    }

    #[test]
    #[should_panic]
    fn build_round_tables_panics_on_odds_above_13() {
        let odds = [
            [1, 1, 1, 1, 1],
            [1, 1, 1, 1, 1],
            [1, 1, 14, 1, 1],
            [1, 1, 1, 1, 1],
            [1, 1, 1, 1, 1],
        ];
        build_round_tables([[0.0; 5]; 5], odds);
    }

    #[test]
    fn build_payout_regions_overlapping_bets() {
        let bets = [
            [1, 2, 0, 0, 0],
            [1, 0, 3, 0, 0],
            [0, 2, 3, 4, 0],
            [1, 2, 3, 4, 1],
        ];
        assert_matches_brute_force(&bets, &[2, 3, 5, 7]);
    }

    #[test]
    fn build_payout_regions_duplicate_bets_sum_odds() {
        let bets = [[1, 1, 1, 1, 1], [1, 1, 1, 1, 1]];
        assert_matches_brute_force(&bets, &[4, 6]);
    }

    #[test]
    fn build_payout_regions_random_bet_sets() {
        // small deterministic LCG so failures are reproducible without a rand dependency
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move |modulus: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % modulus
        };
        for _ in 0..200 {
            let count = next(12) as usize + 1;
            let bets: Vec<[u8; 5]> = (0..count)
                .map(|_| std::array::from_fn(|_| next(5) as u8))
                .collect();
            let odds: Vec<u32> = (0..count).map(|_| next(12) as u32 + 1).collect();
            assert_matches_brute_force(&bets, &odds);
        }
    }

    #[test]
    fn bet_binaries_to_bets_hash_matches_indices_path() {
        // The binaries-based encoder (used by Bets::bets_hash) must produce
        // exactly what the indices path produces for the same bets, across
        // even and odd bet counts (the odd count exercises the zero-pad
        // pending-carry char).
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move |modulus: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % modulus
        };
        // single-bit-per-arena nibbles (0 = no pick), the shape real bet
        // binaries have
        const NIBBLES: [u32; 5] = [0, 1, 2, 4, 8];

        for case in 0..100 {
            let count = next(16) as usize;
            let bins: Vec<u32> = (0..count)
                .map(|_| {
                    (0..5).fold(0, |acc, arena| {
                        acc | (NIBBLES[next(5) as usize] << (arena * 4))
                    })
                })
                .collect();
            let via_binaries = bet_binaries_to_bets_hash(&bins);
            let via_indices = bet_indices_to_bets_hash(
                bins.iter()
                    .map(|&b| binary_to_indices(b))
                    .collect::<Vec<[u8; 5]>>(),
            );
            assert_eq!(via_binaries, via_indices, "bins {bins:?}, case {case}");
        }
    }

    #[test]
    fn bets_hash_roundtrip_indices() {
        // small deterministic LCG so failures are reproducible without a rand dependency
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move |modulus: u64| {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) % modulus
        };
        for i in 0..100 {
            let count = next(12) as usize + 1;
            let mut indices: Vec<[u8; 5]> = (0..count)
                .map(|_| std::array::from_fn(|_| next(5) as u8))
                .collect();
            // force the all-zero case on a fixed iteration: with the seed above the
            // LCG never produces an all-zero bet, so without this the correction
            // path below would never run (and would show as uncovered in coverage)
            if i % 10 == 0 {
                indices[0] = [0; 5];
            }
            // the decode pipeline drops all-zero chunks by design, so an all-zero
            // bet would not survive the roundtrip; pick one pirate for it instead
            for bet in &mut indices {
                if *bet == [0; 5] {
                    bet[0] = 1;
                }
            }
            let hash = bet_indices_to_bets_hash(indices.clone());
            let decoded = bets_hash_to_bet_indices(&hash).unwrap();
            assert_eq!(decoded, indices, "hash {hash}");
        }
    }

    #[test]
    fn round_tables_index_invariant() {
        let stds = [
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.25, 0.25, 0.25, 0.25],
        ];
        let odds = [
            [1, 2, 3, 4, 5],
            [1, 2, 3, 4, 5],
            [1, 2, 3, 4, 5],
            [1, 2, 3, 4, 5],
            [1, 2, 3, 4, 5],
        ];
        let tables = build_round_tables(stds, odds);

        // one entry per non-zero combination of pirate indices
        assert_eq!(tables.bins.len(), 3124);
        assert_eq!(tables.probs.len(), 3124);
        assert_eq!(tables.odds.len(), 3124);
        assert_eq!(tables.ers.len(), 3124);
        assert_eq!(tables.maxbets.len(), 3124);

        // the nested-loop push order matches binary_to_table_index for every
        // combination, so each vec can be looked up by its bet's binary
        for a in 0..=4u8 {
            for b in 0..=4u8 {
                for c in 0..=4u8 {
                    for d in 0..=4u8 {
                        for e in 0..=4u8 {
                            if (a | b | c | d | e) == 0 {
                                continue;
                            }
                            let binary = indices_to_binary([a, b, c, d, e]);
                            assert_eq!(tables.bins[binary_to_table_index(binary)], binary);
                        }
                    }
                }
            }
        }

        // end-to-end spot check of one entry: the odds are the product of the
        // picked pirates' odds, the probability the product of their stds, the
        // maxbet the largest amount that still fits in 1_000_000, and the
        // expected return probability times odds
        let combo = [1u8, 2, 3, 4, 1];
        let idx = binary_to_table_index(indices_to_binary(combo));
        let expected_odds: u32 = combo
            .iter()
            .enumerate()
            .map(|(arena, &index)| odds[arena][index as usize] as u32)
            .product();
        let expected_prob: f64 = combo
            .iter()
            .enumerate()
            .map(|(arena, &index)| stds[arena][index as usize])
            .product();
        assert_eq!(tables.odds[idx], expected_odds);
        assert!((tables.probs[idx] - expected_prob).abs() < 1e-15);
        assert_eq!(tables.maxbets[idx], 1_000_000u32.div_ceil(expected_odds));
        assert!((tables.ers[idx] - expected_prob * expected_odds as f64).abs() < 1e-15);
    }

    #[test]
    fn build_chances_probabilities_sum_to_one() {
        let bets = [[1u8, 4, 2, 2, 0], [1, 0, 2, 2, 4], [0, 4, 2, 2, 4]];
        let bet_odds = [13u32, 26, 52];
        let probabilities = [
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.25, 0.25, 0.25, 0.25],
        ];
        let chances = build_chances(&bets, &bet_odds, probabilities);
        assert!(!chances.is_empty());

        // rows are sorted by payout value and cumulative never decreases
        for pair in chances.windows(2) {
            assert!(pair[1].value >= pair[0].value);
            assert!(pair[1].cumulative >= pair[0].cumulative);
        }

        // the regions partition the outcome space, so probabilities sum to 1
        let total: f64 = chances.iter().map(|c| c.probability).sum();
        assert!((total - 1.0).abs() < 1e-9);

        // tail is 1 - cumulative before the row is added, so it stays within
        // [0, 1] and equals 1 - (cumulative - probability) for every row
        for c in &chances {
            assert!((0.0..=1.0).contains(&c.tail));
            let cumulative_before = c.cumulative - c.probability;
            assert!((c.tail - (1.0 - cumulative_before)).abs() < 1e-9);
        }

        // the largest payout value is not the whole outcome space, so the last
        // tail is not ~0; it is the probability mass beyond the second-largest
        // value, which equals the last row's own probability since the rows sum
        // to 1
        let last = *chances.last().unwrap();
        assert!((last.tail - last.probability).abs() < 1e-9);
    }
}
