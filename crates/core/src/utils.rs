use chrono::{DateTime, TimeZone, Utc};
use chrono_tz::Tz;
use chrono_tz::US::Pacific;

/// Key type accepted by the packed argsorts in this module: `u32` (widened)
/// and `f64` (order-preserving bit transform), the two key types the
/// round-table sorts actually use.
trait SortKey {
    /// Returns an order-preserving unsigned representation of this key:
    /// for finite, non-NaN keys, `a <= b` if and only if
    /// `a.sort_key() <= b.sort_key()`.
    fn sort_key(&self) -> u64;
}

impl SortKey for u32 {
    #[inline]
    fn sort_key(&self) -> u64 {
        u64::from(*self)
    }
}

impl SortKey for f64 {
    #[inline]
    fn sort_key(&self) -> u64 {
        // Map the IEEE-754 ordering onto unsigned-integer ordering: flip
        // every bit of negatives (so more-negative sorts lower) and set the
        // sign bit of positives (so positives sort above all negatives).
        // -0.0 still sorts below +0.0, matching `f64::total_cmp`.
        let b = self.to_bits();
        if b & (1_u64 << 63) != 0 {
            !b
        } else {
            b | (1_u64 << 63)
        }
    }
}

/// Argsort of a 3124-element f64 key slice, returning indices sorted by key
/// ascending.
///
/// Equal keys come out in ascending original-index order: keys and indices
/// are packed into a single u128 and sorted as a total order, so the result
/// is deterministic. NaN is not supported: the order-preserving bit
/// transform does not reproduce `f64::total_cmp`'s "NaN sorts last" rule
/// (positive-payload NaN would sort near the top, negative-payload NaN near
/// the bottom). All real key inputs (odds products, probabilities, expected
/// returns) are finite by construction given validated odds; a
/// `debug_assert!` enforces that in debug builds.
///
/// Panics if the slice length is not 3124.
#[inline]
pub fn argsort_f64_3124(keys: &[f64]) -> Vec<usize> {
    debug_assert!(
        !keys.iter().any(|x| x.is_nan()),
        "argsort_f64_3124 does not support NaN keys"
    );
    argsort_packed_3124(keys)
}

/// Argsort of a 3124-element u32 key slice, returning indices sorted by key
/// ascending. Equal keys come out in ascending original-index order (see
/// [`argsort_f64_3124`]).
///
/// Panics if the slice length is not 3124.
#[inline]
pub fn argsort_u32_3124(keys: &[u32]) -> Vec<usize> {
    argsort_packed_3124(keys)
}

/// Sorts 3124 keys as packed (key, index) values and returns the indices.
///
/// Each element is packed into a single u128: the order-preserving 64-bit
/// key shifted left by 12 bits, with the original index in the low 12 bits
/// (3124 < 2^12). Sorting the packed values with the comparator-free
/// `sort_unstable` therefore yields keys ascending and, for equal keys,
/// indices ascending - a deterministic total order that does not depend on
/// how the unstable sort breaks ties. Self-contained values also mean the
/// sort never re-indexes into the key slice (the old
/// comparator-over-indices form did two random loads per comparison).
fn argsort_packed_3124<T: SortKey>(keys: &[T]) -> Vec<usize> {
    const LEN: usize = 3124;
    const INDEX_BITS: u32 = 12; // 3124 < 2^12
    const INDEX_MASK: u128 = (1 << INDEX_BITS) - 1;

    assert_eq!(keys.len(), LEN, "Slice must have exactly 3124 elements");

    let mut packed: Vec<u128> = keys
        .iter()
        .enumerate()
        .map(|(i, key)| ((key.sort_key() as u128) << INDEX_BITS) | i as u128)
        .collect();
    packed.sort_unstable();
    packed
        .into_iter()
        .map(|v| (v & INDEX_MASK) as usize)
        .collect()
}

#[inline]
pub fn timestamp_to_utc(timestamp: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(timestamp)
        .unwrap()
        .with_timezone(&Utc)
}

#[inline]
pub fn convert_from_utc_to_nst(utc: DateTime<Utc>) -> DateTime<Tz> {
    Pacific.from_utc_datetime(&utc.naive_utc())
}
