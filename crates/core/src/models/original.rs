use crate::round_data::RoundData;

// min/max probability bounds per opening-odds value. Entries are compile-time
// evaluations of the same IEEE divisions the runtime match performed, so
// lookups are bit-identical to computing them. Odds outside 1..=13 (the API
// never produces them) fall back to the runtime division, preserving the old
// match's behavior for arbitrary u8 inputs.
//
// These are const-block initializers rather than const fns: a const fn body
// is emitted into the object file with line mappings, so it shows up as an
// uncovered line in coverage even though it only ever runs at compile time.
const ODDS_MIN: [f64; 14] = {
    let mut table = [0.0; 14];
    let mut odd = 1;
    while odd < 14 {
        table[odd] = 1.0 / (1.0 + odd as f64);
        odd += 1;
    }
    table[13] = 0.0; // odds 13 pins the min bound to 0
    table
};

const ODDS_MAX: [f64; 14] = {
    let mut table = [0.0; 14];
    let mut odd = 1;
    while odd < 14 {
        table[odd] = 1.0 / odd as f64;
        odd += 1;
    }
    table[2] = 1.0; // odds 2 caps the max bound at 1
    table
};

#[derive(Debug, Clone)]
pub struct OriginalModel;

impl OriginalModel {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(round_data: &RoundData) -> [[f64; 5]; 5] {
        make_probabilities(round_data.opening_odds)
    }
}

pub fn make_probabilities(odds: [[u8; 5]; 5]) -> [[f64; 5]; 5] {
    let mut std = [[1.0, 0.0, 0.0, 0.0, 0.0]; 5];
    let mut min = [[1.0, 0.0, 0.0, 0.0, 0.0]; 5];
    let mut max = [[1.0, 0.0, 0.0, 0.0, 0.0]; 5];

    // The renormalized `used` probabilities (std / sum(std)) that used to be
    // kept here as a commented-out block are not reproduced, and no current
    // consumer needs them:
    // - the Python implementation of NFC (rneopets/neofoodclub.py, pre-Rust)
    //   had the same math commented out and only ever returned its std values;
    // - the neofood.club frontend consumes a `used` probabilities field for
    //   every EV/payout/bet-cap calculation, but since it moved onto this
    //   engine through the wasm bindings that field is a plain copy of std -
    //   the pre-migration renormalization was deliberately dropped in
    //   rneopets/neofoodclub#814, so arenas whose rectification cannot close
    //   to sum 1.0 (e.g. odds-13 pirates, pinned to 0.05 and excluded from
    //   rectification) intentionally flow through un-normalized.
    // The commented-out block lives in the git history of this file; the
    // frontend's `used` field is where renormalized values would plug in if
    // that ever changed.

    for arena in 0..5 {
        let mut min_prob: f64 = 0.0;
        let mut max_prob: f64 = 0.0;

        for pirate in 1..5 {
            let odd = odds[arena][pirate];
            let (min_val, max_val) = if (1..=13).contains(&odd) {
                (ODDS_MIN[odd as usize], ODDS_MAX[odd as usize])
            } else {
                let p_o = odd as f64;
                (1.0 / (1.0 + p_o), 1.0 / p_o)
            };

            min[arena][pirate] = min_val;
            max[arena][pirate] = max_val;

            min_prob += min_val;
            max_prob += max_val;
        }

        for pirate in 1..5 {
            let min_original: f64 = min[arena][pirate];
            let max_original: f64 = max[arena][pirate];

            min[arena][pirate] = f64::max(min_original, 1.0 + max_original - max_prob);
            max[arena][pirate] = f64::min(max_original, 1.0 + min_original - min_prob);
            std[arena][pirate] = match odds[arena][pirate] {
                13 => 0.05,
                _ => (min[arena][pirate] + max[arena][pirate]) / 2.0,
            };
        }

        // std is invariant for the whole rectify loop (its only write below is
        // followed by a break), so hoist the total and the exact-1.0 exit
        // check out of the per-level loop. Folding the pirate slice left to
        // right from 0.0 is bit-identical to summing it in an explicit loop.
        let std_total: f64 = std[arena][1..].iter().sum();

        if std_total != 1.0 {
            for rectify_level in 2..13 {
                let mut rectify_count: f64 = 0.0;
                let mut rectify_value: f64 = 0.0;
                let mut max_rectify_value: f64 = 1.0;

                for pirate in 1..5 {
                    if odds[arena][pirate] <= rectify_level {
                        rectify_count += 1.0;
                        rectify_value += std[arena][pirate] - min[arena][pirate];
                        max_rectify_value =
                            f64::min(max_rectify_value, max[arena][pirate] - min[arena][pirate]);
                    }
                }

                if !(std_total - rectify_value > 1.0
                    || rectify_count == 0.0
                    || max_rectify_value * rectify_count < rectify_value + 1.0 - std_total)
                {
                    rectify_value = (rectify_value + 1.0 - std_total) / rectify_count;
                    for pirate in 1..5 {
                        if odds[arena][pirate] <= rectify_level {
                            std[arena][pirate] = min[arena][pirate] + rectify_value;
                        }
                    }
                    break;
                }
            }
        }
    }

    std
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-9;

    // Real-world fixture odds (round 8765), reused from tests/integration_test.rs.
    const OPENING_ODDS: [[u8; 5]; 5] = [
        [1, 11, 3, 2, 4],
        [1, 13, 2, 5, 13],
        [1, 13, 2, 5, 2],
        [1, 2, 8, 5, 5],
        [1, 13, 3, 2, 4],
    ];

    const CURRENT_ODDS: [[u8; 5]; 5] = [
        [1, 11, 3, 2, 3],
        [1, 13, 2, 7, 13],
        [1, 13, 2, 4, 2],
        [1, 2, 10, 6, 6],
        [1, 13, 4, 2, 4],
    ];

    #[test]
    fn test_make_probabilities_bounds_opening_odds() {
        let probs = make_probabilities(OPENING_ODDS);
        for arena in probs.iter() {
            for &p in arena[1..5].iter() {
                assert!((0.0..=1.0).contains(&p), "probability out of bounds: {p}");
            }
        }
    }

    #[test]
    fn test_make_probabilities_bounds_current_odds() {
        let probs = make_probabilities(CURRENT_ODDS);
        for arena in probs.iter() {
            for &p in arena[1..5].iter() {
                assert!((0.0..=1.0).contains(&p), "probability out of bounds: {p}");
            }
        }
    }

    #[test]
    fn test_make_probabilities_sums_to_one_opening_odds() {
        let probs = make_probabilities(OPENING_ODDS);
        for arena in probs.iter() {
            let sum: f64 = arena[1..5].iter().sum();
            assert!(
                (sum - 1.0).abs() < EPSILON,
                "arena probabilities did not sum to 1.0: {sum}"
            );
        }
    }

    #[test]
    fn test_make_probabilities_sums_to_one_current_odds() {
        let probs = make_probabilities(CURRENT_ODDS);
        for arena in probs.iter() {
            let sum: f64 = arena[1..5].iter().sum();
            assert!(
                (sum - 1.0).abs() < EPSILON,
                "arena probabilities did not sum to 1.0: {sum}"
            );
        }
    }

    #[test]
    fn test_make_probabilities_first_column_is_always_one() {
        // index 0 in each arena's row is a fixed placeholder (unused pirate slot)
        let probs = make_probabilities(OPENING_ODDS);
        for arena in probs.iter() {
            assert_eq!(arena[0], 1.0);
        }
    }

    #[test]
    fn test_make_probabilities_all_thirteen_arena_is_pinned() {
        // Documents a deliberate property of the reference model (NOT a bug to fix):
        // pirates at odds 13 are pinned to std = 0.05 and excluded from rectification
        // (the rectify loop only reaches level 12). An arena where all four pirates
        // are at odds 13 therefore has no adjustable pirate and its probabilities sum
        // to 4 x 0.05 = 0.2 instead of 1.0. This faithfully mirrors the original
        // Python model; "normalizing" it would change ER/NE/chance/payout for any
        // round containing an all-13 arena, so the behavior is locked in here.
        let probs = make_probabilities([[1, 13, 13, 13, 13]; 5]);
        for arena in probs.iter() {
            assert_eq!(arena[0], 1.0);
            for &p in arena[1..5].iter() {
                assert!((p - 0.05).abs() < EPSILON, "expected pinned 0.05, got {p}");
            }
            let sum: f64 = arena[1..5].iter().sum();
            assert!(
                (sum - 0.2).abs() < EPSILON,
                "all-13 arena sums to {sum}, not 0.2"
            );
        }
    }

    #[test]
    fn test_original_model_new_matches_make_probabilities() {
        use crate::round_data::RoundData;

        let round_data: RoundData = serde_json::from_str(
            r#"{"foods":null,"round":8765,"start":null,"pirates":[[6,11,4,3],[14,15,2,9],[10,16,18,20],[1,12,13,5],[8,19,17,7]],"currentOdds":[[1,11,3,2,3],[1,13,2,7,13],[1,13,2,4,2],[1,2,10,6,6],[1,13,4,2,4]],"customOdds":null,"openingOdds":[[1,11,3,2,4],[1,13,2,5,13],[1,13,2,5,2],[1,2,8,5,5],[1,13,3,2,4]],"winners":null,"timestamp":null,"changes":null,"lastChange":null}"#,
        )
        .unwrap();

        let from_model = OriginalModel::new(&round_data);
        let expected = make_probabilities(round_data.opening_odds);

        assert_eq!(from_model, expected);
    }

    /// Bit-exactness reference: a verbatim copy of the pre-optimization
    /// make_probabilities (match-based bounds lookup, std_total recomputed
    /// inside the rectify loop). The optimized version must never drift from
    /// this for any u8 odds input, including out-of-range odds that take the
    /// runtime-division fallback.
    fn reference_make_probabilities(odds: [[u8; 5]; 5]) -> [[f64; 5]; 5] {
        let mut std = [[1.0, 0.0, 0.0, 0.0, 0.0]; 5];
        let mut min = [[1.0, 0.0, 0.0, 0.0, 0.0]; 5];
        let mut max = [[1.0, 0.0, 0.0, 0.0, 0.0]; 5];

        for arena in 0..5 {
            let mut min_prob: f64 = 0.0;
            let mut max_prob: f64 = 0.0;

            for pirate in 1..5 {
                let (min_val, max_val) = match odds[arena][pirate] {
                    13 => (0.0, 1.0 / 13.0),
                    2 => (1.0 / 3.0, 1.0),
                    pirate_odd => {
                        let p_o = pirate_odd as f64;
                        (1.0 / (1.0 + p_o), 1.0 / p_o)
                    }
                };

                min[arena][pirate] = min_val;
                max[arena][pirate] = max_val;

                min_prob += min_val;
                max_prob += max_val;
            }

            for pirate in 1..5 {
                let min_original: f64 = min[arena][pirate];
                let max_original: f64 = max[arena][pirate];

                min[arena][pirate] = f64::max(min_original, 1.0 + max_original - max_prob);
                max[arena][pirate] = f64::min(max_original, 1.0 + min_original - min_prob);
                std[arena][pirate] = match odds[arena][pirate] {
                    13 => 0.05,
                    _ => (min[arena][pirate] + max[arena][pirate]) / 2.0,
                };
            }

            for rectify_level in 2..13 {
                let mut rectify_count: f64 = 0.0;
                let mut std_total: f64 = 0.0;
                let mut rectify_value: f64 = 0.0;
                let mut max_rectify_value: f64 = 1.0;

                for pirate in 1..5 {
                    std_total += std[arena][pirate];
                    if odds[arena][pirate] <= rectify_level {
                        rectify_count += 1.0;
                        rectify_value += std[arena][pirate] - min[arena][pirate];
                        max_rectify_value =
                            f64::min(max_rectify_value, max[arena][pirate] - min[arena][pirate]);
                    }
                }

                if std_total == 1.0 {
                    break;
                }

                if !(std_total - rectify_value > 1.0
                    || rectify_count == 0.0
                    || max_rectify_value * rectify_count < rectify_value + 1.0 - std_total)
                {
                    rectify_value = (rectify_value + 1.0 - std_total) / rectify_count;
                    for pirate in 1..5 {
                        if odds[arena][pirate] <= rectify_level {
                            std[arena][pirate] = min[arena][pirate] + rectify_value;
                        }
                    }
                    break;
                }
            }
        }

        std
    }

    #[test]
    fn test_make_probabilities_matches_reference_bit_exact() {
        fn assert_bits_equal(
            got: [[f64; 5]; 5],
            want: [[f64; 5]; 5],
            label: &str,
            odds: [[u8; 5]; 5],
        ) {
            for arena in 0..5 {
                for pirate in 0..5 {
                    assert_eq!(
                        got[arena][pirate].to_bits(),
                        want[arena][pirate].to_bits(),
                        "{label}: arena {arena} pirate {pirate} with odds {odds:?}: \
                         got {:?}, want {:?}",
                        got[arena][pirate],
                        want[arena][pirate]
                    );
                }
            }
        }

        // fixtures and the pinned all-13 arena
        assert_bits_equal(
            make_probabilities(OPENING_ODDS),
            reference_make_probabilities(OPENING_ODDS),
            "opening fixtures",
            OPENING_ODDS,
        );
        assert_bits_equal(
            make_probabilities(CURRENT_ODDS),
            reference_make_probabilities(CURRENT_ODDS),
            "current fixtures",
            CURRENT_ODDS,
        );
        let all_thirteen = [[1, 13, 13, 13, 13]; 5];
        assert_bits_equal(
            make_probabilities(all_thirteen),
            reference_make_probabilities(all_thirteen),
            "all-13 arena",
            all_thirteen,
        );

        // odds outside 1..=13 take the runtime-division fallback, including 0
        // (1.0 / 0.0 = inf) and 255; the old match produced the same inf/NaN
        // propagation, so bit-exactness must hold through it
        let out_of_range: [[u8; 5]; 5] = [
            [1, 0, 14, 200, 255],
            [1, 14, 0, 255, 200],
            [1, 255, 14, 0, 13],
            [1, 13, 255, 14, 0],
            [1, 0, 0, 14, 255],
        ];
        assert_bits_equal(
            make_probabilities(out_of_range),
            reference_make_probabilities(out_of_range),
            "out-of-range odds",
            out_of_range,
        );

        // deterministic pseudo-random u8 odds matrices (LCG, same pattern as
        // the math.rs tests) to catch anything the hand-picked cases miss
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as u8
        };
        for case in 0..2000 {
            let mut odds = [[1u8; 5]; 5];
            for arena in odds.iter_mut() {
                for slot in arena.iter_mut().skip(1) {
                    *slot = next();
                }
            }
            assert_bits_equal(
                make_probabilities(odds),
                reference_make_probabilities(odds),
                &format!("random case {case}"),
                odds,
            );
        }
    }
}
