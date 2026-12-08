#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &str| {
    let _ = neofoodclub::nfc::NeoFoodClub::from_json(data, Some(8000), None, None);
    let _ = neofoodclub::nfc::NeoFoodClub::from_json(
        data,
        Some(8000),
        Some(neofoodclub::nfc::ProbabilityModel::MultinomialLogitModel),
        None,
    );
});
