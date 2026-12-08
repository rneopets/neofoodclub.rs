#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &str| {
    let _ = neofoodclub::nfc::NeoFoodClub::from_url(data, None, None, None);
});
