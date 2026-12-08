#![no_main]

use libfuzzer_sys::fuzz_target;

/// The amounts-hash codec space: each 3-character group is a base-52 code.
/// Code 70304 ("Aaa") means "no amount", and codes 70305..=140607 are amounts
/// 1..=70303. Groups below 70304 are not codes at all; `amounts_hash_to_bet_amounts`
/// normalizes them to None, so only inputs whose groups are all valid codes
/// round-trip exactly.
const AMOUNTS_HASH_BASE: u32 = 70_304;

fn char_index(byte: u8) -> u32 {
    match byte {
        b'a'..=b'z' => (byte - b'a') as u32,
        b'A'..=b'Z' => (byte - b'A' + 26) as u32,
        _ => 52, // invalid; will fail the hash check below
    }
}

fuzz_target!(|data: &str| {
    let bytes = data.as_bytes();

    // Reject anything the decoder would reject (length or character set), and
    // anything containing a group that is not a valid code, since those do not
    // round-trip by design.
    if bytes.len() % 3 != 0 {
        return;
    }
    let all_valid_codes = bytes.chunks_exact(3).all(|group| {
        let code =
            char_index(group[0]) * 52 * 52 + char_index(group[1]) * 52 + char_index(group[2]);
        code >= AMOUNTS_HASH_BASE
    });

    if !all_valid_codes {
        return;
    }

    let Ok(amounts) = neofoodclub::math::amounts_hash_to_bet_amounts(data) else {
        return; // invalid characters; the decoder rejects them
    };

    let reencoded = neofoodclub::math::bet_amounts_to_amounts_hash(&amounts)
        .expect("valid amounts should always re-encode");

    assert_eq!(reencoded, data, "amounts hash did not round-trip");
});
