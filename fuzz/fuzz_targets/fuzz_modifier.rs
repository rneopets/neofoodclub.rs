#![no_main]

use std::collections::HashMap;

use chrono::NaiveTime;
use libfuzzer_sys::fuzz_target;
use neofoodclub::modifier::Modifier;
use neofoodclub::nfc::NeoFoodClub;

// A realistic round with odds changes and a start timestamp, so that
// Modifier::apply exercises the custom-time / changes-filtering path.
const ROUND_JSON: &str = r#"{"foods":[[5,20,24,21,18,7,34,29,38,8],[26,24,20,36,33,40,5,13,8,25],[5,29,22,31,40,27,30,4,8,19],[35,19,36,5,12,37,6,3,29,30],[28,24,36,17,18,9,1,33,19,3]],"round":8765,"start":"2023-05-05T23:14:57+00:00","changes":[{"t":"2023-05-06T00:17:30+00:00","new":7,"old":5,"arena":1,"pirate":3},{"t":"2023-05-06T00:21:43+00:00","new":10,"old":8,"arena":3,"pirate":2}],"pirates":[[6,11,4,3],[14,15,2,9],[10,16,18,20],[1,12,13,5],[8,19,17,7]],"winners":[3,2,3,2,2],"timestamp":"2023-05-06T23:14:20+00:00","lastChange":"2023-05-06T19:21:01+00:00","currentOdds":[[1,11,3,2,3],[1,13,2,7,13],[1,13,2,4,2],[1,2,10,6,6],[1,13,4,2,4]],"openingOdds":[[1,11,3,2,4],[1,13,2,5,13],[1,13,2,5,2],[1,2,8,5,5],[1,13,3,2,4]]}"#;

fuzz_target!(|data: &[u8]| {
    // Byte layout:
    //   [0]     flags, masked down to the four ModifierFlags bits
    //   [1]     custom_odds selector: nonzero -> consume key/value pairs
    //   [2]     custom_time selector: nonzero -> consume a u16 for the time
    //   [3..]   payload bytes for custom_odds / custom_time
    if data.is_empty() {
        return;
    }

    let flags = (data[0] & 0x0F) as i32;

    let payload = data.get(3..).unwrap_or(&[]);

    let mut custom_odds = None;
    if data.get(1).copied().unwrap_or(0) != 0 {
        let mut map = HashMap::new();
        // Keep entries inside the validated Modifier ranges: IDs 1-20, odds 2-13.
        for chunk in payload.chunks_exact(2) {
            let (key, value) = (chunk[0], chunk[1]);
            map.insert(key % 20 + 1, value % 12 + 2);
        }
        custom_odds = Some(map);
    }

    let mut custom_time = None;
    if data.get(2).copied().unwrap_or(0) != 0 {
        if let Some(bytes) = payload.get(..2) {
            let raw = u16::from_le_bytes([bytes[0], bytes[1]]);
            let hour = (raw % 24) as u32;
            let minute = ((raw / 24) % 60) as u32;
            custom_time = NaiveTime::from_hms_opt(hour, minute, 0);
        }
    }

    let Ok(modifier) = Modifier::new(flags, custom_odds, custom_time) else {
        return;
    };

    let Ok(mut nfc) = NeoFoodClub::from_json(ROUND_JSON, Some(8000), None, None) else {
        return;
    };

    let _ = nfc.with_modifier(modifier);
    let _ = nfc.max_ters();
    let _ = nfc.round_dict_data();
});
