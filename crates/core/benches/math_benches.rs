use neofoodclub::math;
use neofoodclub::modifier::{Modifier, ModifierFlags};
use neofoodclub::nfc::{NeoFoodClub, ProbabilityModel};
use neofoodclub::utils::argsort_slice_3124;

fn main() {
    divan::main();
}

// Test data from integration tests
const ROUND_DATA_JSON: &str = r#"
{"foods":[[5,20,24,21,18,7,34,29,38,8],[26,24,20,36,33,40,5,13,8,25],[5,29,22,31,40,27,30,4,8,19],[35,19,36,5,12,37,6,3,29,30],[28,24,36,17,18,9,1,33,19,3]],"round":8765,"start":"2023-05-05T23:14:57+00:00","changes":[{"t":"2023-05-06T00:17:30+00:00","new":7,"old":5,"arena":1,"pirate":3},{"t":"2023-05-06T00:21:43+00:00","new":10,"old":8,"arena":3,"pirate":2},{"t":"2023-05-06T00:21:43+00:00","new":6,"old":5,"arena":3,"pirate":3},{"t":"2023-05-06T00:21:43+00:00","new":6,"old":5,"arena":3,"pirate":4},{"t":"2023-05-06T01:09:14+00:00","new":4,"old":3,"arena":4,"pirate":2},{"t":"2023-05-06T01:48:19+00:00","new":3,"old":4,"arena":0,"pirate":4},{"t":"2023-05-06T02:04:11+00:00","new":4,"old":3,"arena":0,"pirate":4},{"t":"2023-05-06T07:29:28+00:00","new":3,"old":4,"arena":0,"pirate":4},{"t":"2023-05-06T09:44:15+00:00","new":5,"old":6,"arena":3,"pirate":3},{"t":"2023-05-06T09:55:08+00:00","new":4,"old":3,"arena":0,"pirate":2},{"t":"2023-05-06T11:11:17+00:00","new":12,"old":11,"arena":0,"pirate":1},{"t":"2023-05-06T16:29:01+00:00","new":11,"old":12,"arena":0,"pirate":1},{"t":"2023-05-06T17:16:30+00:00","new":3,"old":4,"arena":0,"pirate":2},{"t":"2023-05-06T19:16:49+00:00","new":4,"old":5,"arena":2,"pirate":3},{"t":"2023-05-06T19:21:01+00:00","new":6,"old":5,"arena":3,"pirate":3}],"pirates":[[6,11,4,3],[14,15,2,9],[10,16,18,20],[1,12,13,5],[8,19,17,7]],"winners":[3,2,3,2,2],"timestamp":"2023-05-06T23:14:20+00:00","lastChange":"2023-05-06T19:21:01+00:00","currentOdds":[[1,11,3,2,3],[1,13,2,7,13],[1,13,2,4,2],[1,2,10,6,6],[1,13,4,2,4]],"openingOdds":[[1,11,3,2,4],[1,13,2,5,13],[1,13,2,5,2],[1,2,8,5,5],[1,13,3,2,4]]}
"#;

const ROUND_DATA_URL: &str = r#"/#round=7956&pirates=[[2,8,14,11],[20,7,6,10],[19,4,12,15],[3,1,5,13],[17,16,18,9]]&openingOdds=[[1,2,13,3,5],[1,4,2,4,5],[1,3,13,7,2],[1,13,2,3,3],[1,12,2,6,13]]&currentOdds=[[1,2,13,3,5],[1,4,2,4,6],[1,3,13,7,2],[1,13,2,3,3],[1,8,2,4,12]]&foods=[[26,25,4,9,21,1,33,11,7,10],[12,9,14,35,25,6,21,19,40,37],[17,30,21,39,37,15,29,40,31,10],[10,18,35,9,34,23,27,32,28,12],[11,20,9,33,7,14,4,23,31,26]]&winners=[1,3,4,2,4]&timestamp=2021-02-16T23:47:37%2B00:00"#;

const BET_AMOUNT: u32 = 8000;

#[divan::bench]
fn bench_pirate_bit() {
    divan::black_box(math::pirate_bit(divan::black_box(3), divan::black_box(2)));
}

#[divan::bench]
fn bench_indices_to_binary() {
    divan::black_box(math::indices_to_binary(divan::black_box([1, 2, 3, 4, 1])));
}

#[divan::bench]
fn bench_binary_to_indices() {
    divan::black_box(math::binary_to_indices(divan::black_box(0x48212)));
}

#[divan::bench]
fn bench_bets_hash_to_bet_indices_small() {
    divan::black_box(math::bets_hash_to_bet_indices(divan::black_box("faa")).unwrap());
}

#[divan::bench]
fn bench_bets_hash_to_bet_indices_medium() {
    divan::black_box(
        math::bets_hash_to_bet_indices(divan::black_box("jmbcoemycobmbhofmdcoamyck")).unwrap(),
    );
}

#[divan::bench]
fn bench_bets_hash_to_bet_indices_large() {
    divan::black_box(
        math::bets_hash_to_bet_indices(divan::black_box("dgpqsxgtqsigqqsngrqsegpvsdgfqqsgsqsdgk"))
            .unwrap(),
    );
}

#[divan::bench]
fn bench_bets_hash_to_bet_count() {
    divan::black_box(
        math::bets_hash_to_bet_count(divan::black_box("dgpqsxgtqsigqqsngrqsegpvsdgfqqsgsqsdgk"))
            .unwrap(),
    );
}

#[divan::bench]
fn bench_bet_amounts_to_amounts_hash() {
    let amounts = vec![Some(50), Some(100), Some(150), Some(200), Some(250)];
    divan::black_box(math::bet_amounts_to_amounts_hash(divan::black_box(&amounts)).unwrap());
}

#[divan::bench]
fn bench_amounts_hash_to_bet_amounts() {
    divan::black_box(
        math::amounts_hash_to_bet_amounts(divan::black_box("EmxCoKCoKCglDKUCYqEXkByWBpqzGO"))
            .unwrap(),
    );
}

#[divan::bench]
fn bench_bets_hash_to_bet_binaries() {
    divan::black_box(
        math::bets_hash_to_bet_binaries(divan::black_box("ltqvqwgimhqtvrnywrwvijwnn")).unwrap(),
    );
}

#[divan::bench]
fn bench_bet_indices_to_bets_hash() {
    let indices = vec![[1, 0, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 1, 0, 0]];
    divan::black_box(math::bet_indices_to_bets_hash(divan::black_box(indices)));
}

#[divan::bench]
fn bench_build_payout_regions() {
    let bets = vec![
        [1, 4, 2, 2, 0],
        [1, 0, 2, 2, 4],
        [0, 4, 2, 2, 4],
        [4, 0, 2, 2, 4],
        [0, 1, 2, 2, 0],
    ];
    let bet_odds = vec![13, 26, 52, 13, 26];
    divan::black_box(math::build_payout_regions(
        divan::black_box(&bets),
        divan::black_box(&bet_odds),
    ));
}

#[divan::bench]
fn bench_argsort_slice_3124(bencher: divan::Bencher) {
    // mimics real usage in nfc.rs, e.g. sorting expected-return-per-shot (ers)
    // or probabilities, which are always exactly 3124 elements long
    // (one entry per possible bet combination).
    let values: Vec<f64> = (0..3124usize)
        .map(|i| ((i.wrapping_mul(2654435761)) % 3124) as f64 / 3124.0)
        .collect();
    bencher.bench(|| {
        divan::black_box(argsort_slice_3124(
            divan::black_box(&values),
            |a: &f64, b: &f64| a.total_cmp(b),
        ));
    });
}

// Cold by design: measures a fresh build_round_tables per iteration on the
// fixed literal inputs below; there is no setup worth hoisting.
#[divan::bench]
fn bench_build_round_tables() {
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
    divan::black_box(math::build_round_tables(
        divan::black_box(stds),
        divan::black_box(odds),
    ));
}

#[divan::bench]
fn bench_build_chances() {
    let bets = vec![[1, 4, 2, 2, 0], [1, 0, 2, 2, 4], [0, 4, 2, 2, 4]];
    let bet_odds = vec![13, 26, 52];
    let probabilities = [
        [1.0, 0.25, 0.25, 0.25, 0.25],
        [1.0, 0.25, 0.25, 0.25, 0.25],
        [1.0, 0.25, 0.25, 0.25, 0.25],
        [1.0, 0.25, 0.25, 0.25, 0.25],
        [1.0, 0.25, 0.25, 0.25, 0.25],
    ];
    divan::black_box(math::build_chances(
        divan::black_box(&bets),
        divan::black_box(&bet_odds),
        divan::black_box(probabilities),
    ));
}

// Full-scale (all 3124 bets) versions of the above, matching the hot path exercised
// by every Bets/Odds construction over a complete round (see `Odds::new` in src/odds.rs
// and `NeoFoodClub::make_all_bets` in src/nfc.rs, both of which operate over all 3124
// possible bet combinations rather than a handful).

#[divan::bench]
fn bench_build_payout_regions_full(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let data = nfc.round_dict_data();
    let bets: Vec<[u8; 5]> = data
        .bins
        .iter()
        .map(|&bin| math::binary_to_indices(bin))
        .collect();
    let bet_odds: Vec<u32> = data.odds.clone();

    bencher.bench(|| {
        divan::black_box(math::build_payout_regions(
            divan::black_box(&bets),
            divan::black_box(&bet_odds),
        ));
    });
}

#[divan::bench]
fn bench_build_chances_full(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let data = nfc.round_dict_data();
    let bets: Vec<[u8; 5]> = data
        .bins
        .iter()
        .map(|&bin| math::binary_to_indices(bin))
        .collect();
    let bet_odds: Vec<u32> = data.odds.clone();
    let probabilities = nfc.probabilities();

    bencher.bench(|| {
        divan::black_box(math::build_chances(
            divan::black_box(&bets),
            divan::black_box(&bet_odds),
            divan::black_box(probabilities),
        ));
    });
}

// NeoFoodClub operation benchmarks

// Cold by design: measures from_json (JSON parse + validation + construction)
// from scratch per iteration.
#[divan::bench]
fn bench_nfc_from_json() {
    divan::black_box(
        NeoFoodClub::from_json(
            divan::black_box(ROUND_DATA_JSON),
            Some(BET_AMOUNT),
            None,
            None,
        )
        .unwrap(),
    );
}

// Cold by design: measures from_url (query-string parse + construction) from
// scratch per iteration.
#[divan::bench]
fn bench_nfc_from_url() {
    divan::black_box(
        NeoFoodClub::from_url(
            divan::black_box(ROUND_DATA_URL),
            Some(BET_AMOUNT),
            None,
            None,
        )
        .unwrap(),
    );
}

// Cold by design: each iteration builds a fresh NeoFoodClub, so the measured
// cost is from_json + a cold probabilities() computation (OriginalModel::new
// filling the lazy stds cache).
#[divan::bench]
fn bench_nfc_probabilities() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.probabilities());
}

// Cold by design: each iteration builds a fresh NeoFoodClub, so the measured
// cost is from_json + a cold probabilities() computation (the logit model
// needs Arenas, filling the lazy arenas + stds caches).
#[divan::bench]
fn bench_nfc_probabilities_logit() {
    let nfc = NeoFoodClub::from_json(
        ROUND_DATA_JSON,
        Some(BET_AMOUNT),
        Some(ProbabilityModel::MultinomialLogitModel),
        None,
    )
    .unwrap();
    divan::black_box(nfc.probabilities());
}

// Cold by design: each iteration builds a fresh NeoFoodClub, so the measured
// cost is from_json + probabilities + build_round_tables (the lazy data cache
// is empty on a fresh NeoFoodClub).
#[divan::bench]
fn bench_nfc_round_dict_data() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.round_dict_data());
}

// Cold by design: each iteration builds a fresh NeoFoodClub, so the measured
// cost is from_json + a cold Arenas::new (the lazy arenas cache is empty on a
// fresh NeoFoodClub).
#[divan::bench]
fn bench_nfc_get_arenas() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.get_arenas());
}

// Cold by design: each iteration builds a fresh NeoFoodClub, so the measured
// cost is from_json + a cold Arenas::new + the positives filter.
#[divan::bench]
fn bench_nfc_get_arenas_positives() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.get_arenas().positives());
}

// Bet generation benchmarks

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_max_ter_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_max_ter_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_bustproof_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_bustproof_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_best_gambit_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_best_gambit_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_gambit_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_gambit_bets(divan::black_box(0x12481)).unwrap());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_random_gambit_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_random_gambit_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_winning_gambit_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_winning_gambit_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_random_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_random_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_crazy_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_crazy_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_all_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_all_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_all_max_ter_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_all_max_ter_bets());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_tenbet_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_tenbet_bets(divan::black_box(0x88800)).unwrap());
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and the
// bets from scratch, including the lazy probabilities/round-table computation
// the factory triggers.
#[divan::bench]
fn bench_make_units_bets() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(nfc.make_units_bets(divan::black_box(20)));
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and
// constructs the bets from the hash string from scratch.
#[divan::bench]
fn bench_make_bets_from_hash() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    divan::black_box(
        nfc.make_bets_from_hash(divan::black_box("ltqvqwgimhqtvrnywrwvijwnn"))
            .unwrap(),
    );
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and
// constructs the bets from the binaries from scratch.
#[divan::bench]
fn bench_make_bets_from_binaries() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let binaries = vec![0x80000, 0x8000, 0x800, 0x80, 0x8];
    divan::black_box(nfc.make_bets_from_binaries(divan::black_box(binaries)));
}

// Cold by design: each iteration builds a fresh NeoFoodClub from JSON and
// constructs the bets from the indices from scratch.
#[divan::bench]
fn bench_make_bets_from_indices() {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let indices = vec![[1, 0, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 1, 0, 0]];
    divan::black_box(nfc.make_bets_from_indices(divan::black_box(indices)));
}

// Bet calculation benchmarks

#[divan::bench]
fn bench_get_win_units(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_max_ter_bets();
    bencher.bench_local(|| {
        divan::black_box(nfc.get_win_units(divan::black_box(&bets)));
    });
}

#[divan::bench]
fn bench_get_win_np(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_max_ter_bets();
    bencher.bench_local(|| {
        divan::black_box(nfc.get_win_np(divan::black_box(&bets)));
    });
}

#[divan::bench]
fn bench_expected_return(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_max_ter_bets();
    bencher.bench_local(|| {
        divan::black_box(bets.expected_return(divan::black_box(&nfc)));
    });
}

#[divan::bench]
fn bench_net_expected(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_max_ter_bets();
    bencher.bench_local(|| {
        divan::black_box(bets.net_expected(divan::black_box(&nfc)));
    });
}

#[divan::bench]
fn bench_fill_bet_amounts(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    // fill_bet_amounts overwrites `bet_amounts` from scratch, so generate a
    // fresh, unfilled Bets per iteration (unmeasured) to keep every measured
    // call starting from the same state as the original one-shot bench.
    bencher
        .with_inputs(|| {
            let mut bets = nfc.make_all_bets();
            bets.bet_amounts = None;
            bets
        })
        .bench_local_values(|mut bets| {
            bets.fill_bet_amounts(divan::black_box(&nfc));
            divan::black_box(&bets);
        });
}

// Bet operation benchmarks

#[divan::bench]
fn bench_is_bustproof(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_bustproof_bets().unwrap();
    bencher.bench_local(|| {
        divan::black_box(bets.is_bustproof());
    });
}

#[divan::bench]
fn bench_is_gambit(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_best_gambit_bets();
    bencher.bench_local(|| {
        divan::black_box(bets.is_gambit());
    });
}

#[divan::bench]
fn bench_is_crazy(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_crazy_bets();
    bencher.bench_local(|| {
        divan::black_box(bets.is_crazy());
    });
}

#[divan::bench]
fn bench_is_tenbet(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_tenbet_bets(0x88800).unwrap();
    bencher.bench_local(|| {
        divan::black_box(bets.is_tenbet());
    });
}

#[divan::bench]
fn bench_is_guaranteed_win(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_bustproof_bets().unwrap();
    bencher.bench_local(|| {
        divan::black_box(bets.is_guaranteed_win(divan::black_box(&nfc)));
    });
}

#[divan::bench]
fn bench_count_tenbets(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_tenbet_bets(0x88800).unwrap();
    bencher.bench_local(|| {
        divan::black_box(bets.count_tenbets());
    });
}

// URL and hash benchmarks

#[divan::bench]
fn bench_make_url(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_max_ter_bets();
    bencher.bench_local(|| {
        divan::black_box(nfc.make_url(
            Some(divan::black_box(&bets)),
            divan::black_box(true),
            divan::black_box(false),
        ));
    });
}

#[divan::bench]
fn bench_bets_hash(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_max_ter_bets();
    bencher.bench_local(|| {
        divan::black_box(bets.bets_hash());
    });
}

#[divan::bench]
fn bench_amounts_hash(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let bets = nfc.make_max_ter_bets();
    bencher.bench_local(|| {
        divan::black_box(bets.amounts_hash().unwrap());
    });
}

// Modifier benchmarks

#[divan::bench]
fn bench_nfc_with_modifier_reverse(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let modifier = Modifier::new(ModifierFlags::REVERSE.bits(), None, None).unwrap();
    // with_modifier mutates its receiver and its cache-invalidation path
    // depends on the previous modifier, so hand each iteration a fresh clone
    // (generated unmeasured) to keep every measured call in the same cold
    // state a from_json-constructed NeoFoodClub starts in.
    bencher
        .with_inputs(move || nfc.clone())
        .bench_local_values(move |mut nfc| {
            divan::black_box(
                nfc.with_modifier(divan::black_box(modifier.clone()))
                    .unwrap(),
            );
        });
}

#[divan::bench]
fn bench_nfc_with_modifier_opening_odds(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let modifier = Modifier::new(ModifierFlags::OPENING_ODDS.bits(), None, None).unwrap();
    // See bench_nfc_with_modifier_reverse: a fresh clone per iteration keeps
    // the measured with_modifier call in the same cold state.
    bencher
        .with_inputs(move || nfc.clone())
        .bench_local_values(move |mut nfc| {
            divan::black_box(
                nfc.with_modifier(divan::black_box(modifier.clone()))
                    .unwrap(),
            );
        });
}

#[divan::bench]
fn bench_nfc_with_modifier_charity_corner(bencher: divan::Bencher) {
    let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).unwrap();
    let modifier = Modifier::new(ModifierFlags::CHARITY_CORNER.bits(), None, None).unwrap();
    // See bench_nfc_with_modifier_reverse: a fresh clone per iteration keeps
    // the measured with_modifier call in the same cold state.
    bencher
        .with_inputs(move || nfc.clone())
        .bench_local_values(move |mut nfc| {
            divan::black_box(
                nfc.with_modifier(divan::black_box(modifier.clone()))
                    .unwrap(),
            );
        });
}
