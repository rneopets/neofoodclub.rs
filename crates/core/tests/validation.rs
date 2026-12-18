use neofoodclub::nfc::NeoFoodClub;
use neofoodclub::round_data::RoundData;

fn get_base_round_data() -> RoundData {
    RoundData {
        round: 9300,
        pirates: [
            [1, 2, 3, 4],
            [5, 6, 7, 8],
            [9, 10, 11, 12],
            [13, 14, 15, 16],
            [17, 18, 19, 20],
        ],
        current_odds: [
            [1, 2, 3, 4, 5],
            [1, 6, 7, 8, 9],
            [1, 2, 3, 4, 5],
            [1, 6, 7, 8, 9],
            [1, 2, 3, 4, 5],
        ],
        opening_odds: [
            [1, 2, 3, 4, 5],
            [1, 6, 7, 8, 9],
            [1, 2, 3, 4, 5],
            [1, 6, 7, 8, 9],
            [1, 2, 3, 4, 5],
        ],
        foods: None,
        winners: None,
        custom_odds: None,
        start: None,
        timestamp: None,
        changes: None,
        last_change: None,
    }
}

#[test]
fn test_round_zero() {
    let mut data = get_base_round_data();
    data.round = 0;
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Round number must be greater than 0."));
}

#[test]
fn test_duplicate_pirates() {
    let mut data = get_base_round_data();
    data.pirates[0][0] = 5;
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Pirates must be unique."));
}

#[test]
fn test_invalid_pirate_id() {
    let mut data = get_base_round_data();
    data.pirates[0][0] = 21;
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Pirate IDs must be between 1 and 20."));
}

/// Pins the iteration-order error precedence of the pirate uniqueness/range
/// checks: pirates are scanned arena by arena, left to right, and the first
/// offending pirate decides the error. The duplicate (2) at [0][0] comes
/// before the out-of-range id (25) at [1][0], so uniqueness must win.
#[test]
fn test_pirate_error_order_follows_iteration() {
    let mut data = get_base_round_data();
    data.pirates[0][0] = 2; // duplicates the 2 at [0][1]
    data.pirates[1][0] = 25; // out of range, but later in iteration order
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Pirates must be unique."));

    // The reverse: an out-of-range id earlier in iteration order wins.
    let mut data = get_base_round_data();
    data.pirates[0][0] = 25;
    data.pirates[1][3] = 6; // duplicates the 6 at [1][1]
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Pirate IDs must be between 1 and 20."));
}

#[test]
fn test_current_odds_first_element_not_1() {
    let mut data = get_base_round_data();
    data.current_odds[0][0] = 2;
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("First integer in each arena in odds must be 1."));
}

#[test]
fn test_current_odds_out_of_range() {
    let mut data = get_base_round_data();
    data.current_odds[0][1] = 14;
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Odds must be between 2 and 13."));
}

#[test]
fn test_opening_odds_first_element_not_1() {
    let mut data = get_base_round_data();
    data.opening_odds[0][0] = 2;
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("First integer in each arena in odds must be 1."));
}

#[test]
fn test_opening_odds_out_of_range() {
    let mut data = get_base_round_data();
    data.opening_odds[0][1] = 1;
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Odds must be between 2 and 13."));
}

#[test]
fn test_custom_odds_zero() {
    let mut data = get_base_round_data();
    data.custom_odds = Some([
        [1, 2, 3, 4, 5],
        [1, 6, 7, 8, 0],
        [1, 2, 3, 4, 5],
        [1, 6, 7, 8, 9],
        [1, 2, 3, 4, 5],
    ]);
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Odds must be between 2 and 13."));
}

#[test]
fn test_custom_odds_overflow() {
    let mut data = get_base_round_data();
    data.custom_odds = Some([
        [1, 2, 3, 4, 5],
        [1, 255, 255, 255, 255],
        [1, 2, 3, 4, 5],
        [1, 6, 7, 8, 9],
        [1, 2, 3, 4, 5],
    ]);
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Odds must be between 2 and 13."));
}

#[test]
fn test_custom_odds_first_element_not_1() {
    let mut data = get_base_round_data();
    data.custom_odds = Some([
        [2, 2, 3, 4, 5],
        [1, 6, 7, 8, 9],
        [1, 2, 3, 4, 5],
        [1, 6, 7, 8, 9],
        [1, 2, 3, 4, 5],
    ]);
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("First integer in each arena in odds must be 1."));
}

#[test]
fn test_valid_custom_odds() {
    let mut data = get_base_round_data();
    let custom_odds = [
        [1, 2, 3, 4, 5],
        [1, 12, 7, 8, 9],
        [1, 2, 13, 4, 5],
        [1, 6, 7, 11, 9],
        [1, 2, 3, 4, 10],
    ];
    data.custom_odds = Some(custom_odds);
    let nfc = NeoFoodClub::new(data, None, None, None).expect("valid custom odds");
    assert_eq!(nfc.custom_odds(), custom_odds);
    // calculations must work and produce finite results
    let probs = nfc.probabilities();
    for arena in probs.iter() {
        for p in arena.iter() {
            assert!(p.is_finite());
        }
    }
    assert_eq!(nfc.round_dict_data().odds.len(), 3124);
}

#[test]
fn test_custom_odds_from_json() {
    let json = r#"{"round":9300,"pirates":[[1,2,3,4],[5,6,7,8],[9,10,11,12],[13,14,15,16],[17,18,19,20]],"currentOdds":[[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]],"openingOdds":[[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]],"customOdds":[[1,0,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]]}"#;
    let result = NeoFoodClub::from_json(json, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Odds must be between 2 and 13."));

    let json = r#"{"round":9300,"pirates":[[1,2,3,4],[5,6,7,8],[9,10,11,12],[13,14,15,16],[17,18,19,20]],"currentOdds":[[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]],"openingOdds":[[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]],"customOdds":[[1,12,13,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]]}"#;
    let result = NeoFoodClub::from_json(json, None, None, None);
    assert!(result.is_ok());
}

fn changes_json(arena: u8, pirate: u8) -> String {
    format!(
        r#"{{"round":9300,"pirates":[[1,2,3,4],[5,6,7,8],[9,10,11,12],[13,14,15,16],[17,18,19,20]],"currentOdds":[[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]],"openingOdds":[[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]],"changes":[{{"t":"2023-05-06T00:17:30+00:00","new":7,"old":5,"arena":{arena},"pirate":{pirate}}}]}}"#
    )
}

#[test]
fn test_odds_change_arena_out_of_range() {
    let result = NeoFoodClub::from_json(&changes_json(9, 3), None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Odds change arena must be between 0 and 4."));
}

#[test]
fn test_odds_change_pirate_zero() {
    let result = NeoFoodClub::from_json(&changes_json(1, 0), None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Odds change pirate must be between 1 and 4."));
}

#[test]
fn test_odds_change_pirate_out_of_range() {
    let result = NeoFoodClub::from_json(&changes_json(1, 5), None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Odds change pirate must be between 1 and 4."));
}

#[test]
fn test_valid_odds_change() {
    let result = NeoFoodClub::from_json(&changes_json(4, 1), None, None, None);
    assert!(result.is_ok());
}

#[test]
fn test_invalid_food_id() {
    let mut data = get_base_round_data();
    data.foods = Some([[41; 10]; 5]);
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Food integers must be between 1 and 40."));
}

#[test]
fn test_invalid_winners() {
    let mut data = get_base_round_data();
    data.winners = Some([1, 2, 3, 4, 0]);
    let result = NeoFoodClub::new(data, None, None, None);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Winners must either be all 0, or all 1-4."));
}
