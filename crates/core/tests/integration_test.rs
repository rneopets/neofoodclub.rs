use neofoodclub::math::{self, BET_AMOUNT_HASH_MAX, BET_AMOUNT_MIN};
use neofoodclub::modifier::{Modifier, ModifierFlags};
use neofoodclub::nfc::{NeoFoodClub, ProbabilityModel};

// Round 8765
const ROUND_DATA_JSON: &str = r#"
{"foods":[[5,20,24,21,18,7,34,29,38,8],[26,24,20,36,33,40,5,13,8,25],[5,29,22,31,40,27,30,4,8,19],[35,19,36,5,12,37,6,3,29,30],[28,24,36,17,18,9,1,33,19,3]],"round":8765,"start":"2023-05-05T23:14:57+00:00","changes":[{"t":"2023-05-06T00:17:30+00:00","new":7,"old":5,"arena":1,"pirate":3},{"t":"2023-05-06T00:21:43+00:00","new":10,"old":8,"arena":3,"pirate":2},{"t":"2023-05-06T00:21:43+00:00","new":6,"old":5,"arena":3,"pirate":3},{"t":"2023-05-06T00:21:43+00:00","new":6,"old":5,"arena":3,"pirate":4},{"t":"2023-05-06T01:09:14+00:00","new":4,"old":3,"arena":4,"pirate":2},{"t":"2023-05-06T01:48:19+00:00","new":3,"old":4,"arena":0,"pirate":4},{"t":"2023-05-06T02:04:11+00:00","new":4,"old":3,"arena":0,"pirate":4},{"t":"2023-05-06T07:29:28+00:00","new":3,"old":4,"arena":0,"pirate":4},{"t":"2023-05-06T09:44:15+00:00","new":5,"old":6,"arena":3,"pirate":3},{"t":"2023-05-06T09:55:08+00:00","new":4,"old":3,"arena":0,"pirate":2},{"t":"2023-05-06T11:11:17+00:00","new":12,"old":11,"arena":0,"pirate":1},{"t":"2023-05-06T16:29:01+00:00","new":11,"old":12,"arena":0,"pirate":1},{"t":"2023-05-06T17:16:30+00:00","new":3,"old":4,"arena":0,"pirate":2},{"t":"2023-05-06T19:16:49+00:00","new":4,"old":5,"arena":2,"pirate":3},{"t":"2023-05-06T19:21:01+00:00","new":6,"old":5,"arena":3,"pirate":3}],"pirates":[[6,11,4,3],[14,15,2,9],[10,16,18,20],[1,12,13,5],[8,19,17,7]],"winners":[3,2,3,2,2],"timestamp":"2023-05-06T23:14:20+00:00","lastChange":"2023-05-06T19:21:01+00:00","currentOdds":[[1,11,3,2,3],[1,13,2,7,13],[1,13,2,4,2],[1,2,10,6,6],[1,13,4,2,4]],"openingOdds":[[1,11,3,2,4],[1,13,2,5,13],[1,13,2,5,2],[1,2,8,5,5],[1,13,3,2,4]]}
"#;

// Round 7956
const ROUND_DATA_URL: &str = r#"/#round=7956&pirates=[[2,8,14,11],[20,7,6,10],[19,4,12,15],[3,1,5,13],[17,16,18,9]]&openingOdds=[[1,2,13,3,5],[1,4,2,4,5],[1,3,13,7,2],[1,13,2,3,3],[1,12,2,6,13]]&currentOdds=[[1,2,13,3,5],[1,4,2,4,6],[1,3,13,7,2],[1,13,2,3,3],[1,8,2,4,12]]&foods=[[26,25,4,9,21,1,33,11,7,10],[12,9,14,35,25,6,21,19,40,37],[17,30,21,39,37,15,29,40,31,10],[10,18,35,9,34,23,27,32,28,12],[11,20,9,33,7,14,4,23,31,26]]&winners=[1,3,4,2,4]&timestamp=2021-02-16T23:47:37%2B00:00"#;

// Modified URLs
// winners removed
const ROUND_DATA_URL_NO_WINNERS: &str = r#"/#round=7956&pirates=[[2,8,14,11],[20,7,6,10],[19,4,12,15],[3,1,5,13],[17,16,18,9]]&openingOdds=[[1,2,13,3,5],[1,4,2,4,5],[1,3,13,7,2],[1,13,2,3,3],[1,12,2,6,13]]&currentOdds=[[1,2,13,3,5],[1,4,2,4,6],[1,3,13,7,2],[1,13,2,3,3],[1,8,2,4,12]]&foods=[[26,25,4,9,21,1,33,11,7,10],[12,9,14,35,25,6,21,19,40,37],[17,30,21,39,37,15,29,40,31,10],[10,18,35,9,34,23,27,32,28,12],[11,20,9,33,7,14,4,23,31,26]]&timestamp=2021-02-16T23:47:37%2B00:00"#;

const BET_AMOUNT: u32 = 8000;

fn make_test_nfc() -> NeoFoodClub {
    NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, None).expect("valid test JSON")
}

fn make_test_nfc_logit() -> NeoFoodClub {
    NeoFoodClub::from_json(
        ROUND_DATA_JSON,
        Some(BET_AMOUNT),
        Some(ProbabilityModel::MultinomialLogitModel),
        None,
    )
    .expect("valid test JSON")
}

fn make_test_nfc_with_modifier(modifier: Modifier) -> NeoFoodClub {
    NeoFoodClub::from_json(ROUND_DATA_JSON, Some(BET_AMOUNT), None, Some(modifier))
        .expect("valid test JSON")
}

fn make_test_nfc_from_url() -> NeoFoodClub {
    NeoFoodClub::from_url(ROUND_DATA_URL, Some(BET_AMOUNT), None, None).expect("valid test URL")
}

fn make_test_nfc_from_url_with_modifier(modifier: Modifier) -> NeoFoodClub {
    NeoFoodClub::from_url(ROUND_DATA_URL, Some(BET_AMOUNT), None, Some(modifier))
        .expect("valid test URL")
}

#[cfg(test)]
mod tests {

    // we parallelize our round data calculations, so nothing is guaranteed to be in order
    // so in our tests we will be sorting and comparing that way

    use std::collections::HashMap;

    use chrono::NaiveTime;
    use neofoodclub::{
        bets::BetAmounts, math::pirate_bit, modifier::Modifier, pirates::PartialPirateThings,
    };
    use serde::Deserialize;

    use super::*;

    #[derive(Deserialize)]
    struct MakeUrlFragment {
        round: u16,
        b: String,
        a: String,
    }

    #[test]
    fn test_getters() {
        let nfc = make_test_nfc();

        assert_eq!(nfc.round(), 8765);
        assert_eq!(nfc.bet_amount, Some(8000));
    }

    #[test]
    fn test_from_url() {
        let nfc = make_test_nfc_from_url();

        assert_eq!(nfc.round(), 7956);
        assert_eq!(nfc.bet_amount, Some(8000));
    }

    #[test]
    fn test_max_amount_of_bets_10() {
        let mut nfc = make_test_nfc();
        let new_modifier = Modifier::new(ModifierFlags::EMPTY.bits(), None, None).unwrap();

        nfc.modifier = new_modifier;

        assert_eq!(nfc.max_amount_of_bets(), 10);
    }

    #[test]
    fn test_max_amount_of_bets_15() {
        let mut nfc = make_test_nfc();
        let new_modifier = Modifier::new(ModifierFlags::CHARITY_CORNER.bits(), None, None).unwrap();

        nfc.modifier = new_modifier;

        assert_eq!(nfc.max_amount_of_bets(), 15);
    }

    #[test]
    fn test_bustproof_bets_hash() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        let bets_hash = bets.bets_hash();

        let mut binaries = math::bets_hash_to_bet_binaries(&bets_hash).unwrap();
        binaries.sort_unstable();

        let expected = [4096, 8192, 16400, 16416, 16448, 16512, 32768];

        assert_eq!(binaries, expected);
    }

    #[test]
    fn test_bustproof_amounts_hash() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        let amounts_hash = bets.amounts_hash().unwrap();

        let mut bet_amounts = math::amounts_hash_to_bet_amounts(&amounts_hash.unwrap()).unwrap();

        bet_amounts.sort_unstable();

        let expected = [
            Some(1600),
            Some(2461),
            Some(2461),
            Some(2666),
            Some(2666),
            Some(4571),
            Some(8000),
        ];

        assert_eq!(bet_amounts, expected);
    }

    #[test]
    fn test_make_url() {
        // since the order is not guaranteed, we will be using a querystring parser
        // and then comparing the values

        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        let url = nfc.make_url(Some(&bets), true, false);

        let fragment = url.split_once('#').expect("URL must contain #").1;
        let parsed: MakeUrlFragment =
            serde_qs::from_str(fragment).expect("URL fragment should parse");

        assert_eq!(parsed.round, nfc.round());
        assert_eq!(parsed.b, bets.bets_hash());
        assert_eq!(
            bets.amounts_hash().unwrap().as_deref(),
            Some(parsed.a.as_str())
        );

        let mut binaries = math::bets_hash_to_bet_binaries(&parsed.b).unwrap();
        binaries.sort_unstable();

        let expected_binaries = [4096, 8192, 16400, 16416, 16448, 16512, 32768];

        assert_eq!(binaries, expected_binaries);

        let mut bet_amounts = math::amounts_hash_to_bet_amounts(&parsed.a).unwrap();

        bet_amounts.sort_unstable();

        let expected_bet_amounts = [
            Some(1600),
            Some(2461),
            Some(2461),
            Some(2666),
            Some(2666),
            Some(4571),
            Some(8000),
        ];

        assert_eq!(bet_amounts, expected_bet_amounts);
    }

    #[test]
    fn test_make_url_from_bets() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert_eq!(
            nfc.make_url(Some(&bets), true, false),
            bets.make_url(&nfc, true, false)
        );
    }

    #[test]
    fn test_get_win_units() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert_eq!(nfc.get_win_units(&bets), 20);
    }

    #[test]
    fn test_get_win_np() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert_eq!(nfc.get_win_np(&bets), 32_000);
    }

    #[test]
    fn test_get_win_np_from_url() {
        let nfc = make_test_nfc_from_url();
        let bets = nfc
            .make_bets_from_hash("aukacfukycuulacauutcbukdc")
            .unwrap();

        assert_eq!(nfc.get_win_np(&bets), 192_000);
    }

    #[test]
    fn test_get_win_np_high_odds_manual_amount_capped_not_overflow() {
        // A round whose winning bet has very high integer odds (all-13 current
        // odds) with the max settable amount applied manually. The product
        // `odds * amount` (13^5 = 371,293 x 70,303 ~= 2.6e10) exceeds u32::MAX,
        // so a naive u32 multiply would overflow *before* the 1_000_000 cap is
        // applied (panic in debug, silent wrap in release). The per-bet payout
        // must clamp to the jackpot cap of 1_000_000 instead.
        const HIGH_ODDS_ROUND: &str = r#"{
            "round": 1,
            "pirates": [[1,2,3,4],[5,6,7,8],[9,10,11,12],[13,14,15,16],[17,18,19,20]],
            "openingOdds": [[1,2,3,4,5],[1,2,3,4,5],[1,2,3,4,5],[1,2,3,4,5],[1,2,3,4,5]],
            "currentOdds": [[1,13,13,13,13],[1,13,13,13,13],[1,13,13,13,13],[1,13,13,13,13],[1,13,13,13,13]],
            "winners": [1,1,1,1,1]
        }"#;

        let nfc = NeoFoodClub::from_json(HIGH_ODDS_ROUND, None, None, None).expect("valid round");

        // The bet on pirate index 1 in every arena (binary 0x88888) is the winner.
        let mut bets = nfc.make_bets_from_binaries(vec![0x88888]);
        bets.set_bet_amounts(&Some(BetAmounts::AllSame(BET_AMOUNT_HASH_MAX)))
            .unwrap();

        // Sanity: this bet's integer odds are 13^5, far above the overflow threshold.
        let data = nfc.round_dict_data();
        assert_eq!(data.odds[bets.array_indices[0]], 13u32.pow(5));

        // The overflowing product must clamp to the jackpot cap, not overflow.
        assert_eq!(nfc.get_win_np(&bets), 1_000_000);
    }

    #[test]
    fn test_is_bustproof_true() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert!(bets.is_bustproof());
    }

    #[test]
    fn test_is_bustproof_false() {
        let nfc = make_test_nfc();
        let bets = nfc.make_crazy_bets();

        assert!(!bets.is_bustproof());
    }

    #[test]
    fn test_is_guaranteed_to_win_true() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert!(bets.is_guaranteed_win(&nfc));
    }

    #[test]
    fn test_is_guaranteed_to_win_false() {
        let nfc = make_test_nfc();
        let bets = nfc.make_crazy_bets();

        assert!(!bets.is_guaranteed_win(&nfc));
    }

    #[test]
    fn test_get_winning_pirates() {
        let nfc = make_test_nfc();
        let winners = nfc.winners();

        assert_eq!(winners, [3, 2, 3, 2, 2]);
    }

    #[test]
    fn test_get_winners_binary() {
        let nfc = make_test_nfc();
        let winners = nfc.winners_binary();

        assert_eq!(winners, 148036);
        assert_eq!(winners, 0x24244);
        assert_eq!(winners, 0b100100001001000100);
    }

    #[test]
    fn test_is_over() {
        let nfc = make_test_nfc();
        assert!(nfc.is_over());
    }

    #[test]
    fn test_is_crazy_false() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert!(!bets.is_crazy());
    }

    #[test]
    fn test_is_crazy_true() {
        let nfc = make_test_nfc();
        let bets = nfc.make_crazy_bets();

        assert!(bets.is_crazy());
    }

    #[test]
    fn test_maxter_bets() {
        let nfc = make_test_nfc();
        let bets = nfc.make_max_ter_bets();

        assert!(!bets.is_crazy());
    }

    #[test]
    fn test_is_gambit_false() {
        let nfc = make_test_nfc();
        let bets = nfc.make_crazy_bets();

        assert!(!bets.is_gambit());

        let bets = nfc.make_bustproof_bets().unwrap();
        assert!(!bets.is_gambit());

        let bets = nfc.make_max_ter_bets();
        assert!(!bets.is_gambit());
    }

    #[test]
    fn test_is_gambit_true() {
        let nfc = make_test_nfc();
        let bets = nfc.make_gambit_bets(0x12481).unwrap();

        assert!(bets.is_gambit());
    }

    #[test]
    fn test_bet_amounts_hash_encoding_and_decoding() {
        // every amount the hash can represent round-trips
        (BET_AMOUNT_MIN..=BET_AMOUNT_HASH_MAX).for_each(|amount| {
            let amounts = vec![Some(amount); 10];
            let hash = math::bet_amounts_to_amounts_hash(&amounts).unwrap();
            assert_eq!(
                math::amounts_hash_to_bet_amounts(&hash).unwrap(),
                vec![Some(amount); 10]
            );
        });
    }

    #[test]
    fn test_bet_amounts_hash_encoding_and_decoding_none() {
        // amount too low, returns None
        let amounts = vec![Some(BET_AMOUNT_MIN - 1); 10];
        let hash = math::bet_amounts_to_amounts_hash(&amounts).unwrap();
        assert_eq!(
            math::amounts_hash_to_bet_amounts(&hash).unwrap(),
            vec![None; 10]
        );
    }

    #[test]
    fn test_winning_pirates_from_url() {
        let nfc = make_test_nfc_from_url();

        assert_eq!(nfc.winners(), [1, 3, 4, 2, 4]);
    }

    #[test]
    fn test_bet_hash_encoding() {
        let crazy_hash = "ltqvqwgimhqtvrnywrwvijwnn";

        let nfc = make_test_nfc();

        let bets = nfc.make_bets_from_hash(crazy_hash).unwrap();

        assert_eq!(bets.bets_hash(), crazy_hash);
    }

    #[test]
    fn test_bet_amount_setting() {
        let mut nfc = make_test_nfc();
        nfc.bet_amount = Some(1000);

        assert_eq!(nfc.bet_amount, Some(1000));
    }

    #[test]
    fn test_bet_amount_setting_with_bets() {
        let mut nfc = make_test_nfc();
        nfc.bet_amount = Some(1000);

        let bets = nfc.make_winning_gambit_bets().unwrap();

        assert_eq!(bets.bet_amounts, Some(vec![Some(1000); 10]));
    }

    #[test]
    fn test_arena_ratio() {
        let nfc = make_test_nfc();

        let ratio = nfc.get_arenas().get_arena(0).unwrap().ratio();

        assert!(ratio < 0.0);
    }

    #[test]
    fn test_arena_is_negative() {
        let nfc = make_test_nfc();

        let arena = nfc.get_arenas().get_arena(0).unwrap();

        assert!(arena.is_negative());
    }

    #[test]
    fn test_arena_name() {
        let nfc = make_test_nfc();

        let arena = nfc.get_arenas().get_arena(0).unwrap();

        assert_eq!(arena.get_name(), "Shipwreck");
    }

    #[test]
    fn test_arena_ids() {
        let nfc = make_test_nfc();

        let arena = nfc.get_arenas().get_arena(0).unwrap();

        assert_eq!(arena.ids(), [6, 11, 4, 3]);
    }

    #[test]
    fn test_arena_get_pirate_by_index() {
        let nfc = make_test_nfc();

        let arena = nfc.get_arenas().get_arena(0).unwrap();

        let pirate = arena.get_pirate_by_index(0).unwrap();

        assert_eq!(pirate.id, 6);
    }

    #[test]
    fn test_arenas_get_pirate_by_id() {
        let nfc = make_test_nfc();

        let pirate = nfc.get_arenas().get_pirate_by_id(1).unwrap();

        assert_eq!(pirate.get_name(), "Dan");
    }

    #[test]
    fn test_arenas_get_pirates_by_id() {
        let nfc = make_test_nfc();

        let pirates = nfc.get_arenas().get_pirates_by_id(&[1, 2, 3]);

        assert_eq!(pirates[0].get_name(), "Dan");
        assert_eq!(pirates[1].get_name(), "Sproggie");
        assert_eq!(pirates[2].get_name(), "Orvinn");
    }

    #[test]
    fn test_arenas_get_all_pirates_flat() {
        let nfc = make_test_nfc();

        let pirates = nfc.get_arenas().get_all_pirates_flat();

        assert_eq!(pirates.len(), 20);
    }

    #[test]
    fn test_arenas_get_pirates_from_binary() {
        let nfc = make_test_nfc();

        let pirates = nfc.get_arenas().get_pirates_from_binary(0x12480);

        assert_eq!(pirates.len(), 4);

        assert_eq!(pirates[0].get_name(), "Orvinn");
        assert_eq!(pirates[1].get_name(), "Sproggie");
        assert_eq!(pirates[2].get_name(), "Franchisco");
        assert_eq!(pirates[3].get_name(), "Dan");
    }

    #[test]
    fn test_arenas_get_all_pirates() {
        let nfc = make_test_nfc();

        let pirates = nfc.get_arenas().get_all_pirates();

        assert_eq!(pirates.len(), 5);
    }

    #[test]
    fn test_arenas_best() {
        let nfc = make_test_nfc();

        let best = nfc.get_arenas().best();

        assert_eq!(best[0].get_name(), "Lagoon");
        assert_eq!(best[1].get_name(), "Hidden");
        assert_eq!(best[2].get_name(), "Harpoon");
        assert_eq!(best[3].get_name(), "Shipwreck");
        assert_eq!(best[4].get_name(), "Treasure");
    }

    #[test]
    fn test_arenas_pirate_ids() {
        let nfc = make_test_nfc();

        let ids = nfc.get_arenas().pirate_ids();

        assert_eq!(ids[0], &[6, 11, 4, 3]);
    }

    #[test]
    fn test_partial_pirate_get_image() {
        let nfc = make_test_nfc();

        let pirate = nfc.get_arenas().get_pirate_by_id(1).unwrap();

        assert_eq!(
            pirate.get_image(),
            "http://images.neopets.com/pirates/fc/fc_pirate_1.gif"
        );
    }

    #[test]
    fn test_pirate_positive_foods() {
        let nfc = make_test_nfc();

        let pirate = nfc.get_arenas().get_pirate_by_id(1).unwrap();

        let foods = pirate.positive_foods(&nfc).unwrap();

        assert_eq!(foods, [12, 6]);
    }

    #[test]
    fn test_pirate_positive_foods_none() {
        let nfc = make_test_nfc();

        let pirate = nfc.get_arenas().get_pirate_by_id(4).unwrap();

        let foods = pirate.positive_foods(&nfc);

        assert_eq!(foods, None);
    }

    #[test]
    fn test_pirate_negative_foods_none() {
        let nfc = make_test_nfc();

        let pirate = nfc.get_arenas().get_pirate_by_id(1).unwrap();

        let foods = pirate.negative_foods(&nfc);

        assert_eq!(foods, None);
    }

    #[test]
    fn test_pirate_negative_foods() {
        let nfc = make_test_nfc();

        let pirate = nfc.get_arenas().get_pirate_by_id(2).unwrap();

        let foods = pirate.negative_foods(&nfc).unwrap();

        assert_eq!(foods, [40, 25]);
    }

    #[test]
    fn test_bets_hash_to_bet_count() {
        let bets_hash = "aukacfukycuulacauutcbukdc";
        let bets = math::bets_hash_to_bet_count(bets_hash).unwrap();

        assert_eq!(bets, 10);
    }

    #[test]
    fn test_bet_indices_to_bet_binaries() {
        let bins = neofoodclub::math::bet_indices_to_bet_binaries(vec![
            [1, 0, 0, 0, 0],
            [0, 1, 0, 0, 0],
            [0, 0, 1, 0, 0],
            [0, 0, 0, 1, 0],
            [0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0],
        ]);
        assert_eq!(bins, vec![0x80000, 0x8000, 0x800, 0x80, 0x8, 0x80000]);
    }

    #[test]
    fn test_make_best_gambit_bets() {
        let nfc = make_test_nfc();
        let bets = nfc.make_best_gambit_bets();

        assert!(bets.is_gambit());
    }

    #[test]
    fn test_make_random_gambit_bets() {
        let nfc = make_test_nfc();
        let bets = nfc.make_random_gambit_bets();

        assert!(bets.is_gambit());
    }

    #[test]
    fn test_make_random_bets() {
        let nfc = make_test_nfc();
        let bets = nfc.make_random_bets();

        assert_eq!(bets.len(), nfc.max_amount_of_bets());
    }

    #[test]
    fn test_make_all_bets() {
        let nfc = make_test_nfc();
        let bets = nfc.make_all_bets();

        assert_eq!(bets.len(), 3124);
    }

    #[test]
    fn test_make_gambit_bets_broken() {
        let nfc = make_test_nfc();
        // 0x12480 leaves the last arena empty, so it is not one-per-arena.
        assert!(nfc.make_gambit_bets(0x12480).is_err());
    }

    #[test]
    fn test_make_gambit_bets_two_in_one_arena() {
        let nfc = make_test_nfc();
        // 0x12380 has 5 bits set, but two in arena 3 and none in arena 5.
        let result = nfc.make_gambit_bets(0x12380);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("exactly one pirate per arena"));
    }

    #[test]
    fn test_make_gambit_bets_valid() {
        let nfc = make_test_nfc();
        let bets = nfc.make_gambit_bets(0x12481).unwrap();
        assert!(!bets.is_empty());
    }

    #[test]
    fn test_make_tenbet_bets() {
        let nfc = make_test_nfc();
        let bets = nfc.make_tenbet_bets(0x88800);

        assert_eq!(bets.unwrap().len(), 10);
    }

    #[test]
    fn test_is_tenbet_true() {
        let nfc = make_test_nfc();
        let bets = nfc.make_tenbet_bets(0x88800);

        assert!(bets.unwrap().is_tenbet());
    }

    #[test]
    fn test_is_tenbet_false() {
        let nfc = make_test_nfc();
        let bets = nfc.make_crazy_bets();

        assert!(!bets.is_tenbet());
    }

    #[test]
    fn test_count_tenbets_zero() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert_eq!(bets.count_tenbets(), 0);
    }

    #[test]
    fn test_count_tenbets_one() {
        let nfc = make_test_nfc();
        let bets = nfc.make_tenbet_bets(0x80000);

        assert_eq!(bets.unwrap().count_tenbets(), 1);
    }

    #[test]
    fn test_count_tenbets_two() {
        let nfc = make_test_nfc();
        let bets = nfc.make_tenbet_bets(0x88000);

        assert_eq!(bets.unwrap().count_tenbets(), 2);
    }

    #[test]
    fn test_count_tenbets_three() {
        let nfc = make_test_nfc();
        let bets = nfc.make_tenbet_bets(0x88800);

        assert_eq!(bets.unwrap().count_tenbets(), 3);
    }

    #[test]
    fn test_is_tenbet_false_and_too_few() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert!(!bets.is_tenbet());
    }

    #[test]
    fn test_is_same_as_true_same_order() {
        let nfc = make_test_nfc();
        let a = nfc.make_bets_from_binaries(vec![0x1, 0x2, 0x4]);
        let b = nfc.make_bets_from_binaries(vec![0x1, 0x2, 0x4]);

        assert!(a.is_same_as(&b));
    }

    #[test]
    fn test_is_same_as_true_shuffled_order() {
        let nfc = make_test_nfc();
        let a = nfc.make_bets_from_binaries(vec![0x1, 0x2, 0x4]);
        let b = nfc.make_bets_from_binaries(vec![0x4, 0x1, 0x2]);

        assert!(a.is_same_as(&b));
    }

    #[test]
    fn test_is_same_as_false_different_bet() {
        let nfc = make_test_nfc();
        let a = nfc.make_bets_from_binaries(vec![0x1, 0x2, 0x4]);
        let b = nfc.make_bets_from_binaries(vec![0x1, 0x2, 0x8]);

        assert!(!a.is_same_as(&b));
    }

    #[test]
    fn test_is_same_as_false_duplicate_bet() {
        let nfc = make_test_nfc();
        let a = nfc.make_bets_from_binaries(vec![0x1, 0x2]);
        let b = nfc.make_bets_from_binaries(vec![0x1, 0x2, 0x2]);

        assert!(!a.is_same_as(&b));
    }

    #[test]
    fn test_is_same_as_true_empty() {
        let nfc = make_test_nfc();
        let a = nfc.make_bets_from_binaries(vec![]);
        let b = nfc.make_bets_from_binaries(vec![]);

        assert!(a.is_same_as(&b));
    }

    #[test]
    fn test_identity_sorted() {
        let nfc = make_test_nfc();
        let a = nfc.make_bets_from_binaries(vec![0x4, 0x1, 0x2]);

        let a_identity = a.identity();
        let b_identity = nfc.make_bets_from_binaries(vec![0x1, 0x2, 0x4]).identity();

        assert_eq!(a_identity, b_identity);
        let mut sorted = a_identity.clone();
        sorted.sort_unstable();
        assert_eq!(a_identity, sorted);
    }

    #[test]
    fn test_identity_ignores_amounts() {
        let nfc = make_test_nfc();
        let mut a = nfc.make_bets_from_binaries(vec![0x1, 0x2]);
        let b = nfc.make_bets_from_binaries(vec![0x1, 0x2]);

        a.set_bet_amounts(&Some(BetAmounts::AllSame(99))).unwrap();

        assert_eq!(a.identity(), b.identity());
    }

    #[test]
    fn test_identity_empty() {
        let nfc = make_test_nfc();
        let a = nfc.make_bets_from_binaries(vec![]);

        assert!(a.identity().is_empty());
    }

    #[test]
    fn test_bets_is_empty() {
        let nfc = make_test_nfc();
        let bets = nfc.make_tenbet_bets(0x88800);

        assert!(!bets.unwrap().is_empty());
    }

    #[test]
    fn test_bets_get_binaries() {
        let nfc = make_test_nfc();
        let bets = nfc.make_tenbet_bets(0x88800);

        let binaries = bets.as_ref().unwrap().get_binaries();

        assert_eq!(binaries.len(), 10);
    }

    #[test]
    fn test_nfc_winning_pirates() {
        let nfc = make_test_nfc();
        let pirates = nfc.winning_pirates().unwrap();

        assert_eq!(pirates.len(), 5);
    }

    #[test]
    fn test_make_tenbet_bets_zero_pirates() {
        let nfc = make_test_nfc();
        assert!(nfc.make_tenbet_bets(0).is_err());
    }

    #[test]
    fn test_make_tenbet_bets_too_many_pirates() {
        let nfc = make_test_nfc();
        assert!(nfc.make_tenbet_bets(0x8888888).is_err());
    }

    #[test]
    fn test_bets_expected_return() {
        let nfc = make_test_nfc();
        let bets = nfc.make_max_ter_bets();

        assert!(bets.expected_return(&nfc) > 17.0);
    }

    #[test]
    fn test_bets_net_expected() {
        let nfc = make_test_nfc();
        let bets = nfc.make_max_ter_bets();

        assert!(bets.net_expected(&nfc) > 56316.0);
    }

    #[test]
    fn test_bets_net_expected_no_bet_amount() {
        let mut nfc = make_test_nfc();
        nfc.bet_amount = None;
        let bets = nfc.make_max_ter_bets();

        assert_eq!(bets.net_expected(&nfc), 0.00);
    }

    #[test]
    fn test_bets_set_bet_amounts() {
        let nfc = make_test_nfc();
        let mut bets = nfc.make_max_ter_bets();

        let amounts = neofoodclub::bets::BetAmounts::from_amount(8000);
        bets.set_bet_amounts(&Some(amounts)).unwrap();

        assert_eq!(bets.bet_amounts, Some(vec![Some(8000); 10]));
    }

    #[test]
    fn test_bets_set_bet_amounts_zero() {
        let nfc = make_test_nfc();
        let mut bets = nfc.make_max_ter_bets();

        let amounts = neofoodclub::bets::BetAmounts::from_amount(0);
        bets.set_bet_amounts(&Some(amounts)).unwrap();

        assert_eq!(bets.bet_amounts, None);
    }

    #[test]
    fn test_bets_set_bet_amounts_zero_length() {
        // from_amount now returns AllSame regardless of length
        assert_eq!(
            neofoodclub::bets::BetAmounts::from_amount(8000),
            BetAmounts::AllSame(8000)
        );
    }

    #[test]
    fn test_set_bet_amount_is_not_capped_at_the_hash_maximum() {
        // Amounts above BET_AMOUNT_HASH_MAX are valid bets; only the amounts hash can't
        // represent them. The engine must keep the real amount.
        let mut nfc = make_test_nfc();

        nfc.set_bet_amount(Some(BET_AMOUNT_HASH_MAX + 1));
        assert_eq!(nfc.bet_amount, Some(BET_AMOUNT_HASH_MAX + 1));

        nfc.set_bet_amount(Some(500_000));
        assert_eq!(nfc.bet_amount, Some(500_000));

        // the minimum still applies
        nfc.set_bet_amount(Some(0));
        assert_eq!(nfc.bet_amount, Some(BET_AMOUNT_MIN));

        assert_eq!(
            BetAmounts::from_amount(BET_AMOUNT_HASH_MAX + 1),
            BetAmounts::AllSame(BET_AMOUNT_HASH_MAX + 1)
        );
        assert_eq!(BetAmounts::from_amount(0), BetAmounts::None);
    }

    #[test]
    fn test_amounts_above_hash_max_are_an_error_not_a_wraparound() {
        // 70304 used to collide with "no amount" and 80000 used to silently encode as
        // 80000 % 70304 = 9696. Both must be rejected now.
        for amount in [BET_AMOUNT_HASH_MAX + 1, 80_000, 500_000, u32::MAX] {
            let err = math::bet_amounts_to_amounts_hash(&[Some(50), Some(amount)])
                .expect_err("amount above the hash maximum must not be hashable");
            assert!(
                err.to_string().contains(&amount.to_string()),
                "error should name the amount: {err}"
            );
        }

        // the largest representable amount still round-trips
        let hash = math::bet_amounts_to_amounts_hash(&[Some(BET_AMOUNT_HASH_MAX)]).unwrap();
        assert_eq!(
            math::amounts_hash_to_bet_amounts(&hash).unwrap(),
            vec![Some(BET_AMOUNT_HASH_MAX)]
        );
    }

    #[test]
    fn test_bets_amounts_hashable() {
        let nfc = make_test_nfc();
        let mut bets = nfc.make_max_ter_bets();

        // no amounts at all: hashable, and there is simply no hash
        bets.bet_amounts = None;
        assert!(bets.amounts_hashable());
        assert_eq!(bets.amounts_hash().unwrap(), None);

        bets.set_bet_amounts(&Some(BetAmounts::AllSame(BET_AMOUNT_HASH_MAX)))
            .unwrap();
        assert!(bets.amounts_hashable());
        assert!(bets.amounts_hash().unwrap().is_some());

        bets.set_bet_amounts(&Some(BetAmounts::AllSame(BET_AMOUNT_HASH_MAX + 1)))
            .unwrap();
        assert!(!bets.amounts_hashable());
        assert!(bets.amounts_hash().is_err());
    }

    #[test]
    fn test_make_url_omits_unhashable_amounts_but_keeps_the_bets() {
        let nfc = make_test_nfc();
        let mut bets = nfc.make_max_ter_bets();

        bets.set_bet_amounts(&Some(BetAmounts::AllSame(8000)))
            .unwrap();
        let url = nfc.make_url(Some(&bets), false, false);
        assert!(url.contains("&b="));
        assert!(url.contains("&a="));

        bets.set_bet_amounts(&Some(BetAmounts::AllSame(BET_AMOUNT_HASH_MAX + 1)))
            .unwrap();
        let url = nfc.make_url(Some(&bets), false, false);
        assert!(url.contains(&format!("&b={}", bets.bets_hash())));
        assert!(
            !url.contains("&a="),
            "unhashable amounts must be left out: {url}"
        );
    }

    #[test]
    fn test_fill_bet_amounts_uses_real_amounts_above_the_hash_max() {
        // Before amounts were allowed past the hash maximum, a requested 500,000 was
        // computed as 70,303. Now each bet fills to min(requested, maxbet).
        let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(500_000), None, None)
            .expect("valid round");
        assert_eq!(nfc.bet_amount, Some(500_000));

        let mut bets = nfc.make_max_ter_bets();
        bets.fill_bet_amounts(&nfc);

        let data = nfc.round_dict_data();
        let amounts = bets.bet_amounts.as_ref().unwrap();
        for (amount, &index) in amounts.iter().zip(bets.array_indices.iter()) {
            assert_eq!(*amount, Some(500_000.min(data.maxbets[index])));
        }
        assert!(
            amounts.iter().flatten().any(|&a| a > BET_AMOUNT_HASH_MAX),
            "expected at least one bet above the hash maximum"
        );
    }

    #[test]
    fn test_bustproof_amounts_with_a_huge_bet_amount_do_not_overflow() {
        // amount * lowest_odds is computed in u64. Realistic amounts don't overflow u32 here
        // (the lowest odds are small), so use u32::MAX, which overflows for any odds >= 2.
        let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, Some(u32::MAX), None, None)
            .expect("valid round");
        let bets = nfc.make_bustproof_bets().unwrap();

        let odds = bets.odds_values(&nfc);
        let lowest = *odds.iter().min().unwrap() as u64;
        let expected: Vec<Option<u32>> = odds
            .iter()
            .map(|&odd| Some((u32::MAX as u64 * lowest / odd as u64) as u32))
            .collect();
        assert_eq!(bets.bet_amounts, Some(expected));
    }

    #[test]
    fn test_is_guaranteed_win_with_huge_amounts_does_not_overflow() {
        // odds * amount is computed in u64; u32::MAX * odds would overflow a u32.
        let nfc = make_test_nfc();
        let mut bets = nfc.make_bustproof_bets().unwrap();
        bets.set_bet_amounts(&Some(BetAmounts::AllSame(u32::MAX)))
            .unwrap();
        assert!(bets.is_guaranteed_win(&nfc));
    }

    #[test]
    fn test_betamounts_to_vec_with_hash() {
        let amounts =
            neofoodclub::bets::BetAmounts::AmountHash("EmxCoKCoKCglDKUCYqEXkByWBpqzGO".to_owned());
        // Hash decodes to 9 amounts, so we need to pass 9 as the length
        assert_eq!(
            amounts.to_vec(9).unwrap(),
            Some(vec![
                Some(11463),
                Some(6172),
                Some(6172),
                Some(5731),
                Some(10030),
                Some(8024),
                Some(13374),
                Some(4000),
                Some(3500),
            ])
        );
    }

    #[test]
    fn test_amounts_hash_to_bet_amounts_invalid() {
        let result = math::amounts_hash_to_bet_amounts("🎲");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid amounts hash"));
    }

    #[test]
    fn test_amounts_hash_to_bet_amounts_invalid_length() {
        // Valid charset, invalid length (must be a multiple of 3)
        let result = math::amounts_hash_to_bet_amounts("a");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid amounts hash"));
    }

    #[test]
    fn test_bets_hash_to_bet_count_invalid() {
        let result = math::bets_hash_to_bet_count("🎲");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid bet hash"));
    }

    #[test]
    fn test_make_bets_from_binaries_with_duplicate() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bets_from_binaries(vec![0x80000, 0x8000, 0x800, 0x80, 0x8, 0x80000]);

        assert_eq!(bets.len(), 6);
    }

    #[test]
    fn test_make_bets_from_indices() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bets_from_indices(vec![[0, 1, 2, 3, 4]]);

        assert_eq!(bets.len(), 1);
    }

    #[test]
    fn test_nfc_copy() {
        let nfc = make_test_nfc();
        let new_nfc = nfc.copy(None, None);

        assert_eq!(nfc.round(), new_nfc.round());
    }

    #[test]
    fn test_custom_probabilities_override() {
        let mut nfc = make_test_nfc();

        let default_probs = nfc.probabilities();

        // an arbitrary override, distinct from whatever the model computed
        let custom = [
            [1.0, 0.4, 0.3, 0.2, 0.1],
            [1.0, 0.1, 0.2, 0.3, 0.4],
            [1.0, 0.25, 0.25, 0.25, 0.25],
            [1.0, 0.4, 0.3, 0.2, 0.1],
            [1.0, 0.1, 0.2, 0.3, 0.4],
        ];
        nfc.set_custom_probabilities(Some(custom));

        assert_eq!(nfc.probabilities(), custom);
        assert_ne!(nfc.probabilities(), default_probs);

        // round_dict_data (and everything derived from it, like the
        // max-TER ranking) must reflect the override, not the model.
        assert_eq!(nfc.round_dict_data().probs.len(), 3124);
        let bets = nfc.make_max_ter_bets();
        assert_eq!(bets.len(), 10);

        // clearing the override falls back to the model's own computation.
        nfc.set_custom_probabilities(None);
        assert_eq!(nfc.probabilities(), default_probs);
    }

    #[test]
    fn test_max_ter_reverse() {
        let mut nfc = make_test_nfc_from_url();

        nfc.modifier = Modifier::new(ModifierFlags::REVERSE.bits(), None, None).unwrap();
        let bets = nfc.make_max_ter_bets();

        assert_eq!(
            bets.bet_amounts,
            Some(vec![
                Some(8000),
                Some(8000),
                Some(8000),
                Some(8000),
                Some(8000),
                Some(8000),
                Some(8000),
                Some(8000),
                Some(8000),
                Some(8000),
            ]),
        );
    }

    #[test]
    fn test_make_units_bets_20() {
        let nfc = make_test_nfc();
        let bets = nfc.make_units_bets(20);

        for odd in bets.unwrap().odds_values(&nfc) {
            assert!(odd >= 20);
        }
    }

    #[test]
    fn test_make_units_bets_100() {
        let nfc = make_test_nfc();
        let bets = nfc.make_units_bets(100);

        for odd in bets.unwrap().odds_values(&nfc) {
            assert!(odd >= 100);
        }
    }

    #[test]
    fn test_make_units_bets_300000() {
        let nfc = make_test_nfc();
        let bets = nfc.make_units_bets(300_000);

        assert!(bets.is_none());
    }

    #[test]
    fn test_datetime() {
        let nfc = make_test_nfc();
        let start = nfc.start().as_ref().unwrap();

        let dt = chrono::DateTime::parse_from_rfc3339(start)
            .unwrap()
            .with_timezone(&chrono::Utc);

        assert!(dt < chrono::Utc::now());
    }

    #[test]
    fn test_modifier_custom_odds() {
        let mut custom_odds = HashMap::<u8, u8>::new();
        for id in 1..=20 {
            custom_odds.insert(id, 13);
        }

        let modifier = Modifier::new(ModifierFlags::EMPTY.bits(), Some(custom_odds), None).unwrap();
        let nfc = make_test_nfc_with_modifier(modifier);

        assert_eq!(
            nfc.custom_odds(),
            [
                [1, 13, 13, 13, 13],
                [1, 13, 13, 13, 13],
                [1, 13, 13, 13, 13],
                [1, 13, 13, 13, 13],
                [1, 13, 13, 13, 13]
            ]
        );
    }

    #[test]
    fn test_modifier_custom_time() {
        let control_nfc = make_test_nfc();

        let time = NaiveTime::parse_from_str("12:00:00", "%H:%M:%S").unwrap();

        let modifier = Modifier::new(ModifierFlags::EMPTY.bits(), None, Some(time)).unwrap();

        let nfc = make_test_nfc_with_modifier(modifier);

        let modified_length = nfc.changes().as_ref().unwrap().len();

        let control_length = control_nfc.changes().as_ref().unwrap().len();

        assert_ne!(modified_length, control_length);
    }

    #[test]
    fn test_modifier_custom_time_expect_no_changes() {
        let time = NaiveTime::parse_from_str("16:15:00", "%H:%M:%S").unwrap();

        let modifier = Modifier::new(ModifierFlags::EMPTY.bits(), None, Some(time)).unwrap();

        let nfc = make_test_nfc_with_modifier(modifier);

        assert!(nfc.changes().is_none());
    }

    #[test]
    fn test_modifier_custom_time_expect_4_changes() {
        let time = NaiveTime::parse_from_str("18:00:00", "%H:%M:%S").unwrap();

        let modifier = Modifier::new(ModifierFlags::EMPTY.bits(), None, Some(time)).unwrap();

        let nfc = make_test_nfc_with_modifier(modifier);

        assert_eq!(nfc.changes().as_ref().unwrap().len(), 4);
    }

    #[test]
    fn test_modifier_custom_time_expect_14_changes() {
        let time = NaiveTime::parse_from_str("12:20:00", "%H:%M:%S").unwrap();

        let modifier = Modifier::new(ModifierFlags::EMPTY.bits(), None, Some(time)).unwrap();

        let nfc = make_test_nfc_with_modifier(modifier);

        assert_eq!(nfc.changes().as_ref().unwrap().len(), 14);
    }

    #[test]
    fn test_logit() {
        let nfc = make_test_nfc_logit();
        let bets = nfc.make_best_gambit_bets();

        assert!(bets.is_gambit());
    }

    #[test]
    fn test_last_change_with_timezones() {
        let nfc = make_test_nfc();

        assert_eq!(
            nfc.last_change_nst().unwrap().to_string(),
            "2023-05-06 12:21:01 PDT"
        );

        assert_eq!(
            nfc.last_change_utc().unwrap().to_string(),
            "2023-05-06 19:21:01 UTC"
        );
    }

    #[test]
    fn test_timestamp_with_timezones() {
        let nfc = make_test_nfc();

        assert_eq!(
            nfc.timestamp_nst().unwrap().to_string(),
            "2023-05-06 16:14:20 PDT"
        );

        assert_eq!(
            nfc.timestamp_utc().unwrap().to_string(),
            "2023-05-06 23:14:20 UTC"
        );
    }

    #[test]
    fn test_start_with_timezones() {
        let nfc = make_test_nfc();

        assert_eq!(
            nfc.start_nst().unwrap().to_string(),
            "2023-05-05 16:14:57 PDT"
        );

        assert_eq!(
            nfc.start_utc().unwrap().to_string(),
            "2023-05-05 23:14:57 UTC"
        );
    }

    #[test]
    fn test_timestamp() {
        let nfc = make_test_nfc();

        assert_eq!(
            nfc.timestamp().as_ref().unwrap(),
            "2023-05-06T23:14:20+00:00"
        );
    }

    #[test]
    fn test_last_change() {
        let nfc = make_test_nfc();

        assert_eq!(
            nfc.last_change().as_ref().unwrap(),
            "2023-05-06T19:21:01+00:00"
        );
    }

    #[test]
    fn test_opening_odds() {
        let nfc = make_test_nfc();

        assert_eq!(
            nfc.opening_odds(),
            [
                [1, 11, 3, 2, 4],
                [1, 13, 2, 5, 13],
                [1, 13, 2, 5, 2],
                [1, 2, 8, 5, 5],
                [1, 13, 3, 2, 4]
            ]
        );
    }

    #[test]
    fn test_pirates() {
        let nfc = make_test_nfc();

        assert_eq!(
            nfc.pirates(),
            [
                [6, 11, 4, 3],
                [14, 15, 2, 9],
                [10, 16, 18, 20],
                [1, 12, 13, 5],
                [8, 19, 17, 7]
            ]
        );
    }

    #[test]
    fn test_modified() {
        let nfc = make_test_nfc();

        let mut custom_odds = HashMap::<u8, u8>::new();
        custom_odds.insert(1, 13);

        let modifier = Modifier::new(
            ModifierFlags::EMPTY.bits(),
            Some(custom_odds.clone()),
            NaiveTime::from_hms_opt(12, 0, 0),
        )
        .unwrap();

        let modified_nfc = nfc.copy(None, Some(modifier));

        assert!(modified_nfc.modified());

        assert_ne!(modified_nfc.custom_odds(), *modified_nfc.current_odds());

        assert_eq!(modified_nfc.modifier.custom_odds, Some(custom_odds));
    }

    #[test]
    fn test_to_json() {
        let nfc = make_test_nfc();

        let json = nfc.to_json();

        let new_nfc = NeoFoodClub::from_json(&json, None, None, None).expect("valid JSON");

        assert_eq!(new_nfc.round(), nfc.round());
        assert!(new_nfc.modifier.is_empty());
    }

    #[test]
    fn test_modifier_copy() {
        let mut custom_odds = HashMap::<u8, u8>::new();
        custom_odds.insert(1, 13);

        let modifier = Modifier::new(ModifierFlags::EMPTY.bits(), Some(custom_odds), None).unwrap();

        let new_modifier = modifier.clone();

        assert_eq!(modifier, new_modifier);
    }

    #[test]
    fn test_odds_change_data() {
        let nfc = make_test_nfc();

        let changes = nfc.changes().as_ref().unwrap();
        let odds_change = changes.first().unwrap();

        assert_eq!(odds_change.pirate(&nfc).id, 2);
        assert_eq!(odds_change.arena(), "Lagoon");
    }

    #[test]
    fn test_make_url_all_data() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bustproof_bets().unwrap();

        let url = nfc.make_url(Some(&bets), true, true);

        assert!(url.contains("winners"));
        assert!(url.contains("timestamp"));
    }

    #[test]
    fn test_make_url_all_data_round_trip() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bustproof_bets().unwrap();

        let url = nfc.make_url(Some(&bets), true, true);

        let restored = NeoFoodClub::from_url(&url, None, None, None).expect("valid round-trip URL");

        assert_eq!(restored.round(), nfc.round());
        assert_eq!(restored.foods(), nfc.foods());
        assert_eq!(restored.winners(), nfc.winners());
        assert_eq!(restored.timestamp(), nfc.timestamp());
        assert_eq!(restored.start(), nfc.start());
        assert_eq!(restored.last_change(), nfc.last_change());

        let changes = restored.changes().as_ref().expect("changes preserved");
        let original = nfc.changes().as_ref().expect("fixture has changes");
        assert_eq!(changes.len(), original.len());
        for (restored_change, original_change) in changes.iter().zip(original.iter()) {
            assert_eq!(restored_change.t, original_change.t);
            assert_eq!(restored_change.new, original_change.new);
            assert_eq!(restored_change.old, original_change.old);
            assert_eq!(restored_change.arena_index(), original_change.arena_index());
            assert_eq!(
                restored_change.pirate_index(),
                original_change.pirate_index()
            );
        }
    }

    #[test]
    fn test_from_url_cc_perk_without_trailing_slash() {
        // build CC URLs by hand: ROUND_DATA_URL starts with "/#", so dropping
        // the leading "/#" lets us test "/15" with and without a trailing slash
        let round_params = &ROUND_DATA_URL[2..];
        let url_no_slash = format!("https://neofood.club/15#{round_params}");
        let url_with_slash = format!("https://neofood.club/15/#{round_params}");

        let nfc = NeoFoodClub::from_url(&url_no_slash, None, None, None).expect("valid URL");
        assert!(nfc.modifier.is_charity_corner());
        assert_eq!(nfc.max_amount_of_bets(), 15);

        let nfc = NeoFoodClub::from_url(&url_with_slash, None, None, None).expect("valid URL");
        assert!(nfc.modifier.is_charity_corner());
        assert_eq!(nfc.max_amount_of_bets(), 15);

        // a plain URL gets no perk
        let nfc = NeoFoodClub::from_url(
            format!("https://neofood.club/#{round_params}").as_str(),
            None,
            None,
            None,
        )
        .expect("valid URL");
        assert!(!nfc.modifier.is_charity_corner());
        assert_eq!(nfc.max_amount_of_bets(), 10);
    }

    #[test]
    fn test_make_url_all_data_no_bets() {
        let nfc = make_test_nfc();

        let url = nfc.make_url(None, true, false);

        assert_eq!(url, "https://neofood.club/#round=8765");
    }

    #[test]
    fn test_make_all_max_ter_bets() {
        let nfc = make_test_nfc();

        let bets = nfc.make_all_max_ter_bets();

        assert_eq!(bets.len(), 3124);
    }

    #[test]
    fn test_is_outdated_lock() {
        let nfc = make_test_nfc();

        // our test data is from 2023-05-06
        // this is probably always going to be true
        assert!(nfc.is_outdated_lock());
    }

    #[test]
    #[cfg(feature = "tables")]
    fn test_bets_table() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bustproof_bets().unwrap();

        let table = bets.table(&nfc);

        assert_eq!(
            table,
            r#"
+---+-----------+----------+----------+---------+---------+
| # | Shipwreck | Lagoon   | Treasure | Hidden  | Harpoon |
+=========================================================+
| 1 |           | Sproggie |          |         |         |
|---+-----------+----------+----------+---------+---------|
| 2 |           | Fairfax  |          |         |         |
|---+-----------+----------+----------+---------+---------|
| 3 |           | Stuff    |          |         |         |
|---+-----------+----------+----------+---------+---------|
| 4 |           | Gooblah  |          | Dan     |         |
|---+-----------+----------+----------+---------+---------|
| 5 |           | Gooblah  |          | Stripey |         |
|---+-----------+----------+----------+---------+---------|
| 6 |           | Gooblah  |          | Ned     |         |
|---+-----------+----------+----------+---------+---------|
| 7 |           | Gooblah  |          | Edmund  |         |
+---+-----------+----------+----------+---------+---------+
"#
            .trim()
        )
    }

    #[test]
    #[cfg(feature = "tables")]
    fn test_bets_stats_table() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bustproof_bets().unwrap();

        let table = bets.stats_table(&nfc);

        assert_eq!(
            table,
            r#"
+---+------+---------+---------+--------+---------+-----------+----------+----------+---------+---------+
| # | Odds |    ER   |    NE   | MaxBet |   Hex   | Shipwreck |  Lagoon  | Treasure |  Hidden | Harpoon |
+=======================================================================================================+
| 1 |   7  | 1.283:1 | 1295.12 | 142858 | 0x02000 |           | Sproggie |          |         |         |
|---+------+---------+---------+--------+---------+-----------+----------+----------+---------+---------|
| 2 |  13  | 0.650:1 | -861.35 |  76924 | 0x08000 |           |  Fairfax |          |         |         |
|---+------+---------+---------+--------+---------+-----------+----------+----------+---------+---------|
| 3 |  13  | 0.650:1 | -861.35 |  76924 | 0x01000 |           |   Stuff  |          |         |         |
|---+------+---------+---------+--------+---------+-----------+----------+----------+---------+---------|
| 4 |   4  | 1.477:1 | 3817.04 | 250000 | 0x04080 |           |  Gooblah |          |   Dan   |         |
|---+------+---------+---------+--------+---------+-----------+----------+----------+---------+---------|
| 5 |  20  | 1.692:1 | 1107.41 |  50000 | 0x04040 |           |  Gooblah |          | Stripey |         |
|---+------+---------+---------+--------+---------+-----------+----------+----------+---------+---------|
| 6 |  12  | 1.577:1 | 1537.39 |  83334 | 0x04020 |           |  Gooblah |          |   Ned   |         |
|---+------+---------+---------+--------+---------+-----------+----------+----------+---------+---------|
| 7 |  12  | 1.577:1 | 1537.39 |  83334 | 0x04010 |           |  Gooblah |          |  Edmund |         |
+---+------+---------+---------+--------+---------+-----------+----------+----------+---------+---------+"#
            .trim()
        )
    }

    #[test]
    #[cfg(feature = "tables")]
    fn test_bets_stats_table_reverse_mer() {
        let nfc = make_test_nfc_with_modifier(
            Modifier::new(ModifierFlags::REVERSE.bits(), None, None).unwrap(),
        );

        let bets = nfc.make_max_ter_bets();

        let table = bets.stats_table(&nfc);

        assert_eq!(
            table,
            r#"
+----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------+
|  # | Odds |    ER   |    NE    | MaxBet |   Hex   | Shipwreck |  Lagoon |  Treasure  | Hidden |  Harpoon  |
+===========================================================================================================+
|  1 |  78  | 0.336:1 | -5309.00 |  12821 | 0x10108 |   Orvinn  |         |  Tailhook  |        |   Puffo   |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
|  2 |  78  | 0.336:1 | -5309.00 |  12821 | 0x10408 |   Orvinn  |         | Franchisco |        |   Puffo   |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
|  3 |  78  | 0.336:1 | -5309.00 |  12821 | 0x11400 |   Orvinn  |  Stuff  | Franchisco |        |           |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
|  4 |  78  | 0.336:1 | -5309.00 |  12821 | 0x11100 |   Orvinn  |  Stuff  |  Tailhook  |        |           |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
|  5 |  78  | 0.336:1 | -5309.00 |  12821 | 0x18400 |   Orvinn  | Fairfax | Franchisco |        |           |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
|  6 |  78  | 0.336:1 | -5309.00 |  12821 | 0x18100 |   Orvinn  | Fairfax |  Tailhook  |        |           |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
|  7 |  104 | 0.342:1 | -5262.09 |  9616  | 0x21402 |   Lucky   |  Stuff  | Franchisco |        | Federismo |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
|  8 |  104 | 0.342:1 | -5262.09 |  9616  | 0x28402 |   Lucky   | Fairfax | Franchisco |        | Federismo |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
|  9 |  104 | 0.342:1 | -5262.09 |  9616  | 0x28102 |   Lucky   | Fairfax |  Tailhook  |        | Federismo |
|----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------|
| 10 |  104 | 0.342:1 | -5262.09 |  9616  | 0x21102 |   Lucky   |  Stuff  |  Tailhook  |        | Federismo |
+----+------+---------+----------+--------+---------+-----------+---------+------------+--------+-----------+"#
            .trim()
        )
    }

    #[test]
    fn test_is_guaranteed_win_no_bet_amounts() {
        let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, None, None, None).expect("valid JSON");

        let bets = nfc.make_bustproof_bets().unwrap();

        assert!(!bets.is_guaranteed_win(&nfc));
    }

    #[test]
    fn test_imake_bets_from_array_indices() {
        let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, None, None, None).expect("valid JSON");

        let bets = nfc
            .make_bets_from_array_indices(vec![1, 2, 3, 4, 5, 6])
            .unwrap();

        assert_eq!(bets.len(), 6);
    }

    #[test]
    fn test_make_bets_from_array_indices_out_of_range() {
        let nfc = NeoFoodClub::from_json(ROUND_DATA_JSON, None, None, None).expect("valid JSON");

        // valid indices, including the last one
        assert!(nfc.make_bets_from_array_indices(vec![0, 3123]).is_ok());

        // one past the end
        let result = nfc.make_bets_from_array_indices(vec![3124]);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("3124"));
    }

    #[test]
    fn test_set_bet_amounts_error() {
        let nfc = make_test_nfc();

        let mut bets = nfc.make_max_ter_bets();
        let result = bets.set_bet_amounts(&Some(BetAmounts::Amounts(vec![None; 1])));

        assert!(result.is_err());
    }

    #[test]
    fn test_is_guaranteed_win_none_bet_amounts() {
        let nfc = make_test_nfc();

        let mut bets = nfc.make_bustproof_bets().unwrap();
        bets.set_bet_amounts(&Some(BetAmounts::Amounts(vec![
            None,
            None,
            None,
            None,
            None,
            None,
            Some(1000),
        ])))
        .unwrap();

        assert!(!bets.is_guaranteed_win(&nfc));
    }

    #[test]
    fn test_is_guaranteed_win_negative_bet_amounts() {
        let nfc = make_test_nfc();

        let mut bets = nfc.make_max_ter_bets();
        bets.set_bet_amounts(&Some(BetAmounts::Amounts(vec![Some(0); 10])))
            .unwrap();

        assert!(!bets.is_guaranteed_win(&nfc));
    }

    #[test]
    fn test_invalid_gambit() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bets_from_binaries(vec![0x1]);

        assert!(!bets.is_gambit());
    }

    #[test]
    fn test_most_likely_winner() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bets_from_binaries(vec![0x1, 0x10]);

        assert_eq!(bets.odds.most_likely_winner().unwrap().value, 4);
    }

    #[test]
    fn test_empty_bets_semantics() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bets_from_binaries(vec![]);
        assert!(bets.is_empty());
        assert_eq!(bets.count_tenbets(), 0);
        assert!(!bets.is_crazy());
        assert!(bets.odds.most_likely_winner().is_none());

        // a non-empty set still returns Some
        let bets = nfc.make_bets_from_binaries(vec![0x1, 0x10]);
        assert!(bets.odds.most_likely_winner().is_some());
    }

    #[test]
    fn test_best_odds() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bets_from_binaries(vec![0x1, 0x11]);

        assert_eq!(bets.odds.best().value, 28);
    }

    #[test]
    fn test_partial_rate() {
        let nfc = make_test_nfc();

        let bets = nfc.make_bets_from_binaries(vec![0x1, 0x20, 0x01248, 0x01244, 0x01240]);

        let rate = bets.odds.partial_rate();

        // 0.18350651041666674 but it can differ slightly on different systems
        assert!(rate < 0.19);
        assert!(rate > 0.18);
    }

    #[test]
    fn test_modifier_new_panic_pirate_id() {
        let mut custom_odds = HashMap::<u8, u8>::new();
        custom_odds.insert(21, 13);

        let result = Modifier::new(ModifierFlags::empty().bits(), Some(custom_odds), None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid pirate ID"));
    }

    #[test]
    fn test_modifier_new_panic_odds() {
        let mut custom_odds = HashMap::<u8, u8>::new();
        custom_odds.insert(1, 14);

        let result = Modifier::new(ModifierFlags::empty().bits(), Some(custom_odds), None);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid odds"));
    }

    #[test]
    fn test_modifier_opening_odds() {
        let modifier = Modifier::new(ModifierFlags::OPENING_ODDS.bits(), None, None).unwrap();

        let nfc = make_test_nfc_with_modifier(modifier);

        assert_eq!(nfc.custom_odds(), nfc.opening_odds());
    }

    #[test]
    fn test_from_url_double_hash_ok() {
        // split_once('#') splits at first '#'; second '#' lands in query string
        // serde_qs may succeed or fail — either way no panic
        let result = NeoFoodClub::from_url(
            format!("{ROUND_DATA_URL}#aaaaaa").as_str(),
            None,
            None,
            None,
        );
        // result is either Ok or Err — both are acceptable, no panic expected
        let _ = result;
    }

    #[test]
    fn test_from_url_cc_perk() {
        let nfc = NeoFoodClub::from_url(format!("/15{ROUND_DATA_URL}").as_str(), None, None, None)
            .expect("valid URL");

        let bets = nfc.make_max_ter_bets();

        assert!(nfc.modifier.is_charity_corner());
        assert!(nfc.make_url(Some(&bets), false, false).contains("/15/"))
    }

    #[test]
    fn test_get_win_np_no_bet_amount() {
        let nfc = NeoFoodClub::from_url(ROUND_DATA_URL, None, None, None).expect("valid URL");

        let bets = nfc.make_bets_from_binaries(vec![0x1]);

        assert_eq!(nfc.get_win_np(&bets), 0)
    }

    #[test]
    fn test_winners_none() {
        let nfc =
            NeoFoodClub::from_url(ROUND_DATA_URL_NO_WINNERS, None, None, None).expect("valid URL");

        let mut bets = nfc.make_bets_from_binaries(vec![0x1]);
        bets.set_bet_amounts(&Some(BetAmounts::Amounts(vec![Some(8000); 1])))
            .unwrap();

        assert!(nfc.winning_pirates().is_none());
        assert_eq!(nfc.winners(), [0; 5]);
        assert_eq!(nfc.get_win_units(&bets), 0);
        assert_eq!(nfc.get_win_np(&bets), 0)
    }

    #[test]
    fn test_is_over_winners_none() {
        let nfc =
            NeoFoodClub::from_url(ROUND_DATA_URL_NO_WINNERS, None, None, None).expect("valid URL");

        assert!(!nfc.is_over());
    }

    #[test]
    fn test_make_winning_gambit_winners_none() {
        let nfc =
            NeoFoodClub::from_url(ROUND_DATA_URL_NO_WINNERS, None, None, None).expect("valid URL");

        assert!(nfc.make_winning_gambit_bets().is_none());
    }

    #[test]
    fn test_is_outdated_lock_without_start() {
        let nfc = NeoFoodClub::from_url(ROUND_DATA_URL, None, None, None).expect("valid URL");

        assert!(nfc.is_outdated_lock());
    }

    /// Helper function to calculate DST offset difference between start_date and day_after
    /// This mirrors the logic in is_outdated_lock
    fn calculate_dst_offset_diff(start_date: &str) -> chrono::Duration {
        use chrono::DateTime;
        use chrono_tz::OffsetComponents;
        use neofoodclub::utils::convert_from_utc_to_nst;

        let start_utc = DateTime::parse_from_rfc3339(start_date)
            .unwrap()
            .with_timezone(&chrono::Utc);

        let day_after = start_utc
            .checked_add_signed(chrono::Duration::try_days(1).unwrap())
            .unwrap();

        let start_nst = convert_from_utc_to_nst(start_utc);
        let day_after_nst = convert_from_utc_to_nst(day_after);

        let start_offset = start_nst.offset().dst_offset();
        let day_after_offset = day_after_nst.offset().dst_offset();

        day_after_offset - start_offset
    }

    /// Helper function to check if a round is outdated with a mocked "now" time
    /// This mirrors the logic in is_outdated_lock but accepts a custom now parameter
    fn is_outdated_with_mocked_time(start_date: &str, now: &str) -> bool {
        use chrono::DateTime;
        use chrono_tz::OffsetComponents;
        use neofoodclub::utils::convert_from_utc_to_nst;

        let start_utc = DateTime::parse_from_rfc3339(start_date)
            .unwrap()
            .with_timezone(&chrono::Utc);

        let day_after = start_utc
            .checked_add_signed(chrono::Duration::try_days(1).unwrap())
            .unwrap();

        let start_nst = convert_from_utc_to_nst(start_utc);
        let day_after_nst = convert_from_utc_to_nst(day_after);

        let start_offset = start_nst.offset().dst_offset();
        let day_after_offset = day_after_nst.offset().dst_offset();

        let difference = day_after_offset - start_offset;

        let now_utc = DateTime::parse_from_rfc3339(now)
            .unwrap()
            .with_timezone(&chrono::Utc);

        // Return true if outdated (i.e., NOT in valid range)
        !(start_utc <= now_utc && now_utc <= day_after + difference)
    }

    #[test]
    fn test_dst_offset_spring_forward() {
        // March 9, 2024 at 2am PST (10:00 UTC) - day before spring forward
        // On March 10, DST begins (clocks "spring forward" at 2:00 AM to 3:00 AM)
        // So start is PST (-8) and day_after is PDT (-7), difference is +1 hour
        let start_date = "2024-03-09T10:00:00+00:00";
        let diff = calculate_dst_offset_diff(start_date);
        assert_eq!(diff, chrono::Duration::try_hours(1).unwrap());
    }

    #[test]
    fn test_dst_offset_fall_back() {
        // November 2, 2024 at 3am PDT (10:00 UTC) - day before fall back
        // On November 3 at 2:00 AM PDT (09:00 UTC), DST ends (clocks "fall back" to 1:00 AM PST)
        // Start: Nov 2 at 10:00 UTC = 3:00 AM PDT (DST offset = -7)
        // Day after: Nov 3 at 10:00 UTC = 2:00 AM PST (DST offset = -8, after transition)
        // Difference: -8 - (-7) = -1 hour
        let start_date = "2024-11-02T10:00:00+00:00";
        let diff = calculate_dst_offset_diff(start_date);
        assert_eq!(diff, chrono::Duration::try_hours(-1).unwrap());
    }

    #[test]
    fn test_dst_offset_no_transition() {
        // January 15, 2024 - no DST transition
        // Both dates are in PST, so difference is 0
        let start_date = "2024-01-15T10:00:00+00:00";
        let diff = calculate_dst_offset_diff(start_date);
        assert_eq!(diff, chrono::Duration::zero());
    }

    #[test]
    fn test_dst_offset_during_dst() {
        // July 15, 2024 - during DST, no transition
        // Both dates are in PDT, so difference is 0
        let start_date = "2024-07-15T10:00:00+00:00";
        let diff = calculate_dst_offset_diff(start_date);
        assert_eq!(diff, chrono::Duration::zero());
    }

    #[test]
    fn test_dst_offset_exact_spring_forward_moment() {
        // March 10, 2024 at 2:00 AM PST = 10:00 AM UTC (exact moment of spring forward)
        let start_date = "2024-03-10T10:00:00+00:00";
        let diff = calculate_dst_offset_diff(start_date);
        // Since we're on the day of transition, start_date is already in PDT
        // and day after is also in PDT, so no difference
        assert_eq!(diff, chrono::Duration::zero());
    }

    #[test]
    fn test_dst_offset_exact_fall_back_moment() {
        // November 3, 2024 at 2:00 AM PDT = 09:00 AM UTC (exact moment of fall back)
        let start_date = "2024-11-03T09:00:00+00:00";
        let diff = calculate_dst_offset_diff(start_date);
        // Since we're on the day of transition, start_date is already in PST
        // and day after is also in PST, so no difference
        assert_eq!(diff, chrono::Duration::zero());
    }

    #[test]
    fn test_outdated_lock_spring_forward_before_dst() {
        // Round starts March 9, 2024 at 2:00 AM PST (10:00 UTC) - day before spring forward
        // Spring forward happens at 2:00 AM PST on March 10 (clocks jump to 3:00 AM PDT)
        // DST offset difference: +1 hour (day_after is in PDT, start is in PST)
        // Valid range: March 9 10:00 UTC to March 10 11:00 UTC (25 UTC hours)
        let start = "2024-03-09T10:00:00+00:00";

        // 1 hour after start - should NOT be outdated
        let now = "2024-03-09T11:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 12 hours after start - should NOT be outdated
        let now = "2024-03-09T22:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 24 hours after start - should NOT be outdated (DST compensation adds 1 hour)
        let now = "2024-03-10T10:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 25 hours after start - should NOT be outdated (still within range)
        let now = "2024-03-10T11:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 25 hours 1 second after start - should be outdated
        let now = "2024-03-10T11:00:01+00:00";
        assert!(is_outdated_with_mocked_time(start, now));
    }

    #[test]
    fn test_outdated_lock_fall_back_before_dst() {
        // Round starts November 2, 2024 at 3:00 AM PDT (10:00 UTC) - day before fall back
        // Fall back happens at 2:00 AM PDT on November 3 (clocks fall back to 1:00 AM PST)
        // DST offset difference: -1 hour (day_after is in PST, start is in PDT)
        // Valid range: November 2 10:00 UTC to November 3 09:00 UTC (23 UTC hours)
        let start = "2024-11-02T10:00:00+00:00";

        // 1 hour after start - should NOT be outdated
        let now = "2024-11-02T11:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 12 hours after start - should NOT be outdated
        let now = "2024-11-02T22:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 23 hours after start - should NOT be outdated (still within range)
        let now = "2024-11-03T09:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 23 hours 1 second after start - should be outdated (DST compensation subtracts 1 hour)
        let now = "2024-11-03T09:00:01+00:00";
        assert!(is_outdated_with_mocked_time(start, now));

        // 24 hours after start - should be outdated
        let now = "2024-11-03T10:00:00+00:00";
        assert!(is_outdated_with_mocked_time(start, now));
    }

    #[test]
    fn test_outdated_lock_no_dst_transition() {
        // Round starts January 15, 2024 at 10:00 UTC (normal winter day, no DST)
        let start = "2024-01-15T10:00:00+00:00";

        // Right at start - should NOT be outdated
        let now = "2024-01-15T10:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 12 hours after start - should NOT be outdated
        let now = "2024-01-15T22:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 23 hours 59 minutes after start - should NOT be outdated
        let now = "2024-01-16T09:59:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // Exactly 24 hours after start - should NOT be outdated (boundary case)
        let now = "2024-01-16T10:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 24 hours 1 second after start - should be outdated
        let now = "2024-01-16T10:00:01+00:00";
        assert!(is_outdated_with_mocked_time(start, now));
    }

    #[test]
    fn test_outdated_lock_during_dst_summer() {
        // Round starts July 15, 2024 at 10:00 UTC (during DST, no transition)
        let start = "2024-07-15T10:00:00+00:00";

        // 1 second before start - should be outdated (before valid range)
        let now = "2024-07-15T09:59:59+00:00";
        assert!(is_outdated_with_mocked_time(start, now));

        // Right at start - should NOT be outdated
        let now = "2024-07-15T10:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 24 hours after start - should NOT be outdated
        let now = "2024-07-16T10:00:00+00:00";
        assert!(!is_outdated_with_mocked_time(start, now));

        // 24 hours 1 second after start - should be outdated
        let now = "2024-07-16T10:00:01+00:00";
        assert!(is_outdated_with_mocked_time(start, now));
    }

    #[test]
    fn test_make_url_no_winners() {
        let nfc =
            NeoFoodClub::from_url(ROUND_DATA_URL_NO_WINNERS, None, None, None).expect("valid URL");

        let bets = nfc.make_max_ter_bets();

        assert!(!nfc.is_over());
        assert!(!nfc.make_url(Some(&bets), false, true).contains("winners"));
    }

    #[test]
    fn test_bustproof_with_one_positive() {
        let nfc = make_test_nfc_from_url();
        let bets = nfc.make_bustproof_bets().unwrap();

        assert!(bets.is_guaranteed_win(&nfc));
        assert_eq!(nfc.get_arenas().positives().len(), 1);
    }

    #[test]
    fn test_bustproof_with_three_positives() {
        let custom_odds = {
            let mut custom_odds = HashMap::<u8, u8>::new();
            custom_odds.insert(19, 4);
            custom_odds.insert(14, 5);
            custom_odds
        };

        let modifier = Modifier::new(ModifierFlags::EMPTY.bits(), Some(custom_odds), None).unwrap();

        let nfc = make_test_nfc_from_url_with_modifier(modifier);

        let arenas = nfc.get_arenas();
        assert_eq!(arenas.get_pirate_by_id(19).unwrap().current_odds, 4);
        assert_eq!(arenas.get_pirate_by_id(14).unwrap().current_odds, 5);

        let bets = nfc.make_bustproof_bets().unwrap();

        assert!(bets.is_guaranteed_win(&nfc));
        assert_eq!(arenas.positives().len(), 3);
    }

    #[test]
    fn test_bustproof_with_no_positives() {
        let custom_odds = {
            let mut custom_odds = HashMap::<u8, u8>::new();
            custom_odds.insert(9, 2);
            custom_odds.insert(16, 2);
            custom_odds.insert(17, 2);
            custom_odds.insert(18, 2);
            custom_odds
        };

        let modifier = Modifier::new(ModifierFlags::EMPTY.bits(), Some(custom_odds), None).unwrap();

        let nfc = make_test_nfc_from_url_with_modifier(modifier);

        let bets = nfc.make_bustproof_bets();

        assert!(bets.is_none());
    }

    #[test]
    fn test_with_modifier() {
        let custom_odds = {
            let mut custom_odds = HashMap::<u8, u8>::new();
            custom_odds.insert(19, 4);
            custom_odds.insert(14, 5);
            custom_odds
        };

        let mut nfc = make_test_nfc();

        assert!(nfc.modifier.is_empty());

        let modifier = Modifier::new(ModifierFlags::REVERSE.bits(), None, None).unwrap();

        nfc.with_modifier(modifier).unwrap();

        let reverse_mer = nfc.make_max_ter_bets();

        assert!(nfc.modifier.is_reverse());

        let another_modifier = Modifier::new(
            ModifierFlags::OPENING_ODDS.bits(),
            Some(custom_odds.clone()),
            None,
        )
        .unwrap();

        nfc.with_modifier(another_modifier.clone()).unwrap();

        assert!(nfc.modifier.is_opening_odds());

        let mer = nfc.make_max_ter_bets();

        assert_ne!(reverse_mer.get_binaries(), mer.get_binaries());

        let another_another_modifier = Modifier::new(
            ModifierFlags::EMPTY.bits(),
            Some(custom_odds),
            Some(NaiveTime::from_hms_opt(12, 0, 0).unwrap()),
        )
        .unwrap();

        nfc.with_modifier(another_another_modifier.clone()).unwrap();

        assert_eq!(
            another_modifier.custom_odds,
            another_another_modifier.custom_odds
        );
        assert_ne!(
            another_modifier.custom_time,
            another_another_modifier.custom_time
        );
    }

    #[test]
    fn test_with_modifier_transactional_on_failure() {
        // Round data whose start falls on 2023-03-12, the US/Pacific DST
        // spring-forward day, where 02:30 local time does not exist.
        const DST_ROUND_DATA_JSON: &str = r#"{"round":9300,"pirates":[[1,2,3,4],[5,6,7,8],[9,10,11,12],[13,14,15,16],[17,18,19,20]],"currentOdds":[[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]],"openingOdds":[[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5],[1,6,7,8,9],[1,2,3,4,5]],"start":"2023-03-12T11:00:00+00:00","changes":[{"t":"2023-03-13T00:17:30+00:00","new":7,"old":5,"arena":1,"pirate":3}]}"#;

        let mut nfc = NeoFoodClub::from_json(DST_ROUND_DATA_JSON, Some(BET_AMOUNT), None, None)
            .expect("valid test JSON");

        // Prime the caches and record pre-call state.
        let probs_before = nfc.probabilities();
        let tables_before = nfc.round_dict_data().clone();
        let modified_before = nfc.modified();
        let modifier_before = nfc.modifier.clone();

        let bad_modifier = Modifier::new(
            ModifierFlags::EMPTY.bits(),
            None,
            Some(NaiveTime::from_hms_opt(2, 30, 0).unwrap()),
        )
        .unwrap();

        assert!(nfc.with_modifier(bad_modifier).is_err());

        // The failed call must leave the object completely unchanged.
        assert_eq!(nfc.modifier, modifier_before);
        assert_eq!(nfc.modified(), modified_before);
        assert_eq!(nfc.probabilities(), probs_before);
        assert_eq!(nfc.round_dict_data().odds, tables_before.odds);
        assert_eq!(nfc.round_dict_data().maxbets, tables_before.maxbets);
        assert_eq!(nfc.round_dict_data().bins, tables_before.bins);
    }

    #[test]
    fn test_clear_caches() {
        let mut nfc = make_test_nfc();

        // populate every lazy cache clear_caches is responsible for resetting
        nfc.get_arenas();
        nfc.probabilities();
        let ters_before = nfc.max_ters().clone();
        let bets_before = nfc.make_max_ter_bets().bets_hash();

        nfc.clear_caches();

        // a full cache reset must not change any recomputed value
        assert_eq!(nfc.get_arenas().arenas.len(), 5);
        assert_eq!(nfc.max_ters().clone(), ters_before);
        assert_eq!(nfc.make_max_ter_bets().bets_hash(), bets_before);
    }

    #[test]
    fn test_clear_caches_keeps_modifier_custom_odds() {
        // Build an object whose current odds differ from opening odds, with the
        // OPENING_ODDS modifier so custom_odds() resolves to the opening odds.
        let modifier = Modifier::new(ModifierFlags::OPENING_ODDS.bits(), None, None).unwrap();
        let mut nfc = make_test_nfc_with_modifier(modifier);

        assert_eq!(nfc.custom_odds(), nfc.opening_odds());
        assert_ne!(nfc.custom_odds(), *nfc.current_odds());

        let tables_before = nfc.round_dict_data().clone();

        nfc.clear_caches();

        // The modifier-derived custom odds must survive a cache clear.
        assert_eq!(nfc.custom_odds(), nfc.opening_odds());
        assert_eq!(nfc.round_dict_data().odds, tables_before.odds);
        assert_eq!(nfc.round_dict_data().maxbets, tables_before.maxbets);
        assert_eq!(nfc.round_dict_data().bins, tables_before.bins);
    }

    #[test]
    fn test_mer_and_gmer_not_equal() {
        let mut nfc = make_test_nfc();

        let mer = nfc.make_max_ter_bets();
        let gmer = nfc
            .with_modifier(Modifier::new(ModifierFlags::GENERAL.bits(), None, None).unwrap())
            .unwrap()
            .make_max_ter_bets();
        let reset_mer = nfc
            .with_modifier(Modifier::new(ModifierFlags::EMPTY.bits(), None, None).unwrap())
            .unwrap()
            .make_max_ter_bets();

        assert_ne!(mer.get_binaries(), gmer.get_binaries());
        assert_eq!(mer.get_binaries(), reset_mer.get_binaries());
    }

    #[test]
    fn test_mer_and_omer_not_equal() {
        let mut nfc = make_test_nfc();

        let mer = nfc.make_max_ter_bets();

        let opening_odds_nfc = nfc
            .with_modifier(Modifier::new(ModifierFlags::OPENING_ODDS.bits(), None, None).unwrap())
            .unwrap();

        let omer = opening_odds_nfc.make_max_ter_bets();

        let reset_mer = nfc
            .with_modifier(Modifier::new(ModifierFlags::EMPTY.bits(), None, None).unwrap())
            .unwrap()
            .make_max_ter_bets();

        assert_ne!(mer.get_binaries(), omer.get_binaries());
        assert_eq!(mer.get_binaries(), reset_mer.get_binaries());
    }

    #[test]
    fn test_odds_bust_some() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bets_from_binaries(vec![0x11111]);

        let bust = bets.odds.bust();
        assert!(bust.is_some());
    }

    #[test]
    fn test_odds_chances() {
        let nfc = make_test_nfc();
        let bets = nfc.make_bets_from_binaries(vec![0x1, 0x2]);

        let chances = bets.odds.chances();
        assert!(!chances.is_empty());
    }

    #[test]
    fn test_round_data_timestamps() {
        let nfc = make_test_nfc();

        assert!(nfc.round_data.start_nst().is_some());
        assert!(nfc.round_data.last_change_nst().is_some());
        assert!(nfc.round_data.timestamp_nst().is_some());
        assert!(nfc.round_data.start_utc().is_some());
        assert!(nfc.round_data.last_change_utc().is_some());
        assert!(nfc.round_data.timestamp_utc().is_some());
    }

    #[test]
    fn test_odds_change_methods() {
        let nfc = make_test_nfc();
        let changes = nfc.round_data.changes.as_ref().unwrap();
        let first_change = &changes[0];

        assert!(first_change.pirate(&nfc).id > 0);
        assert!(first_change.pirate_id(&nfc) > 0);
        assert!(!first_change.arena().is_empty());
        assert!(first_change.pirate_index() > 0 && first_change.pirate_index() <= 4);
        assert!(first_change.arena_index() < 5);
        assert!(first_change.timestamp_nst().to_string().contains("2023"));
        assert!(first_change.timestamp_utc().to_string().contains("2023"));
    }

    #[test]
    fn test_pirate_methods() {
        use neofoodclub::pirates::PartialPirateThings;

        let nfc = make_test_nfc();
        let pirate = nfc.get_arenas().arenas[0].pirates[0];

        assert!(pirate.binary() > 0);
        assert!(!pirate.get_name().is_empty());
        assert!(pirate
            .get_image()
            .contains("http://images.neopets.com/pirates/fc/fc_pirate_"));
    }

    #[test]
    fn test_partial_pirate_traits() {
        use neofoodclub::pirates::{PartialPirate, PartialPirateThings};

        let partial_pirate = PartialPirate { id: 1 };
        assert_eq!(partial_pirate.get_name(), "Dan");
        assert_eq!(
            partial_pirate.get_image(),
            "http://images.neopets.com/pirates/fc/fc_pirate_1.gif"
        );
    }

    #[test]
    fn test_arena_methods() {
        let nfc = make_test_nfc();
        let arena = &nfc.get_arenas().arenas[0];

        assert_eq!(arena.get_name(), "Shipwreck");
        assert_eq!(arena.best().len(), 4);
        assert_eq!(arena.ids().len(), 4);
        assert!(arena.ratio().is_finite());
        assert!(arena.get_pirate_by_index(0).is_some());
        assert!(arena.get_pirate_by_index(10).is_none());
    }

    #[test]
    fn test_arenas_collection_methods() {
        let nfc = make_test_nfc();
        let arenas = nfc.get_arenas();

        assert!(arenas.get_pirate_by_id(1).is_some());
        assert!(arenas.get_pirate_by_id(99).is_none());
        assert!(!arenas.get_pirates_by_id(&[1, 2, 3]).is_empty());
        assert_eq!(arenas.get_all_pirates_flat().len(), 20);
        assert_eq!(arenas.get_pirates_from_binary(0x11111).len(), 5);
        assert_eq!(arenas.best().len(), 5);
        assert!(arenas.get_arena(0).is_some());
        assert!(arenas.get_arena(10).is_none());
    }

    #[test]
    fn test_math_functions() {
        use neofoodclub::math::{
            amounts_hash_to_bet_amounts, bets_hash_check, binary_to_indices, indices_to_binary,
            pirate_bit, random_full_pirates_binary,
        };

        assert_eq!(pirate_bit(3, 2), 0x200);
        assert_eq!(pirate_bit(0, 2), 0);
        assert_eq!(indices_to_binary([0, 1, 2, 3, 4]), 0x08421);
        assert_eq!(random_full_pirates_binary().count_ones(), 5);
        assert_eq!(binary_to_indices(1), [0, 0, 0, 0, 4]);
        assert!(bets_hash_check("abcdefg").is_ok());
        assert!(bets_hash_check("abcdefz").is_err());
        assert_eq!(
            amounts_hash_to_bet_amounts("AaYAbWAcUAdSAeQ").unwrap(),
            vec![Some(50), Some(100), Some(150), Some(200), Some(250)]
        );
        assert!(amounts_hash_to_bet_amounts("invalid!").is_err());
    }

    #[test]
    fn test_binary_to_indices() {
        use neofoodclub::math::binary_to_indices;

        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    for l in 0..4 {
                        for m in 0..4 {
                            assert_eq!(
                                binary_to_indices(
                                    pirate_bit(i, 0)
                                        | pirate_bit(j, 1)
                                        | pirate_bit(k, 2)
                                        | pirate_bit(l, 3)
                                        | pirate_bit(m, 4)
                                ),
                                [i, j, k, l, m]
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_modifier_flags() {
        use neofoodclub::modifier::ModifierFlags;

        let empty = Modifier::new(ModifierFlags::EMPTY.bits(), None, None).unwrap();
        assert!(empty.is_empty());

        let general = Modifier::new(ModifierFlags::GENERAL.bits(), None, None).unwrap();
        assert!(general.is_general());

        let opening = Modifier::new(ModifierFlags::OPENING_ODDS.bits(), None, None).unwrap();
        assert!(opening.is_opening_odds());

        let reverse = Modifier::new(ModifierFlags::REVERSE.bits(), None, None).unwrap();
        assert!(reverse.is_reverse());

        let cc = Modifier::new(ModifierFlags::CHARITY_CORNER.bits(), None, None).unwrap();
        assert!(cc.is_charity_corner());

        let copy = general.clone();
        assert_eq!(general, copy);
    }

    #[test]
    fn test_bet_amounts_variants() {
        let hash = BetAmounts::AmountHash("AaYAbWAcUAdSAeQ".to_string());
        assert_eq!(
            hash.to_vec(10).unwrap().unwrap(),
            vec![Some(50), Some(100), Some(150), Some(200), Some(250)]
        );

        let amounts = BetAmounts::Amounts(vec![Some(1000), Some(2000), None]);
        assert_eq!(
            amounts.to_vec(3).unwrap(),
            Some(vec![Some(1000), Some(2000)])
        );

        let all_same = BetAmounts::AllSame(5000);
        assert_eq!(all_same.to_vec(5).unwrap(), Some(vec![Some(5000); 5]));
        assert_eq!(all_same.to_vec(0).unwrap(), None);

        assert_eq!(BetAmounts::None.to_vec(5).unwrap(), None);
        assert_eq!(BetAmounts::from_amount(5000), BetAmounts::AllSame(5000));
        assert_eq!(BetAmounts::from_amount(0), BetAmounts::None);
    }

    #[test]
    fn test_bets_methods() {
        use neofoodclub::bets::Bets;

        let nfc = make_test_nfc();

        // Test construction methods
        let bets = Bets::try_new(&nfc, vec![1, 2, 3], BetAmounts::AllSame(5000));
        assert!(bets.is_ok());

        let bets_with_amount = Bets::new_with_amount(&nfc, vec![1, 2, 3], Some(5000));
        assert!(bets_with_amount.bet_amounts.is_some());

        // Test various methods on bets
        let bets = nfc.make_bets_from_binaries(vec![0x1, 0x2, 0x4]);
        assert!(!bets.bets_hash().is_empty());
        assert!(!bets.is_crazy());
        assert!(bets.net_expected(&nfc).is_finite());
        assert!(bets.expected_return(&nfc) > 0.0);
        assert_eq!(bets.get_indices().len(), 3);
        assert_eq!(bets.get_binaries().len(), 3);
        assert_eq!(bets.len(), 3);
        assert!(!bets.is_empty());
        assert!(!bets.make_url(&nfc, false, false).is_empty());

        // Test crazy bets
        let crazy = nfc.make_bets_from_binaries(vec![0x11111; 10]);
        assert!(crazy.is_crazy());

        // Test empty bets
        let empty = nfc.make_bets_from_binaries(vec![]);
        assert!(empty.is_empty());

        // Test new_with_amount on empty indices (covers set_bet_amount_all_same early return)
        let empty_with_amount = Bets::new_with_amount(&nfc, vec![], Some(5000));
        assert!(empty_with_amount.is_empty());
        assert!(empty_with_amount.bet_amounts.is_none());

        // Test set_bet_amounts with None (covers early return)
        let mut bets_with_amounts = nfc.make_bets_from_binaries(vec![0x1, 0x2]);
        bets_with_amounts
            .set_bet_amounts(&Some(BetAmounts::AllSame(5000)))
            .unwrap();
        assert!(bets_with_amounts.bet_amounts.is_some());
        bets_with_amounts.set_bet_amounts(&None).unwrap();
        assert!(bets_with_amounts.bet_amounts.is_none());
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod panic_tests {
    use std::collections::HashMap;

    use neofoodclub::{
        bets::BetAmounts, modifier::Modifier, nfc::NeoFoodClub, round_data::RoundData,
    };

    use crate::{make_test_nfc, ROUND_DATA_JSON, ROUND_DATA_URL};

    fn get_valid_round_data() -> RoundData {
        serde_json::from_str(ROUND_DATA_JSON).unwrap()
    }

    #[test]
    fn test_modifier_new_panic_pirate_id_gt() {
        let mut custom_odds = HashMap::new();
        custom_odds.insert(21, 2);
        let result = Modifier::new(0, Some(custom_odds), None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid pirate ID"));
    }

    #[test]
    fn test_modifier_new_panic_pirate_id_lt() {
        let mut custom_odds = HashMap::new();
        custom_odds.insert(0, 2);
        let result = Modifier::new(0, Some(custom_odds), None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid pirate ID"));
    }

    #[test]
    fn test_modifier_new_panic_odds_gt() {
        let mut custom_odds = HashMap::new();
        custom_odds.insert(1, 14);
        let result = Modifier::new(0, Some(custom_odds), None);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid odds"));
    }

    #[test]
    fn test_modifier_new_panic_odds_lt() {
        let mut custom_odds = HashMap::new();
        custom_odds.insert(1, 1);
        let result = Modifier::new(0, Some(custom_odds), None);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid odds"));
    }

    #[test]
    fn test_set_bet_amounts_error_len() {
        let nfc = make_test_nfc();
        let mut bets = nfc.make_crazy_bets();
        // AllSame never causes an error, so use Amounts instead
        let amounts = BetAmounts::Amounts(vec![Some(100); 5]);
        let result = bets.set_bet_amounts(&Some(amounts));

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Bet amounts must be the same length as bet indices, or None."));
    }

    #[test]
    fn test_set_bet_amounts_allsame_never_errors() {
        let nfc = make_test_nfc();
        let mut bets = nfc.make_crazy_bets();
        // AllSame should never cause an error, regardless of bet count
        let amounts = BetAmounts::AllSame(5000);
        let result = bets.set_bet_amounts(&Some(amounts));

        assert!(result.is_ok());
        assert_eq!(bets.bet_amounts, Some(vec![Some(5000); bets.len()]));
    }

    #[test]
    fn test_bets_new_with_amount() {
        let nfc = make_test_nfc();
        let indices: Vec<usize> = (0..10).collect();

        // new_with_amount should never return an error
        let bets = neofoodclub::bets::Bets::new_with_amount(&nfc, indices.clone(), Some(7500));

        assert_eq!(bets.len(), 10);
        assert_eq!(bets.bet_amounts, Some(vec![Some(7500); 10]));
    }

    #[test]
    fn test_bets_new_with_amount_none() {
        let nfc = make_test_nfc();
        let indices: Vec<usize> = (0..10).collect();

        // new_with_amount with None should create bets with no amounts
        let bets = neofoodclub::bets::Bets::new_with_amount(&nfc, indices.clone(), None);

        assert_eq!(bets.len(), 10);
        assert_eq!(bets.bet_amounts, None);
    }

    #[test]
    fn test_bets_hash_to_bet_indices_invalid() {
        let result = neofoodclub::math::bets_hash_to_bet_indices("z");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid bet hash"));
    }

    #[test]
    fn test_amounts_hash_to_bet_amounts_invalid() {
        let result = neofoodclub::math::amounts_hash_to_bet_amounts("!");
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid amounts hash"));
    }

    #[test]
    fn test_from_json_invalid() {
        let result = NeoFoodClub::from_json("not json", None, None, None);
        assert!(result.is_err());
    }

    #[test]
    fn test_from_url_panic_no_hash() {
        let result = NeoFoodClub::from_url("no-hash-in-url", None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("No NeoFoodClub data found in URL"));
    }

    #[test]
    fn test_from_url_invalid_qs() {
        let result = NeoFoodClub::from_url("#?boom", None, None, None);
        assert!(result.is_err());
    }

    #[test]
    fn test_make_gambit_bets_wrong_bit_count() {
        let nfc = make_test_nfc();
        assert!(nfc.make_gambit_bets(0b1).is_err());
    }

    #[test]
    fn test_make_tenbet_bets_too_many_pirates() {
        let nfc = make_test_nfc();
        let result = nfc.make_tenbet_bets(0b11);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("You can only pick 1 pirate per arena."));
    }

    #[test]
    #[should_panic]
    fn test_timestamp_to_utc_panic() {
        neofoodclub::utils::timestamp_to_utc("invalid");
    }

    // region: validate_round_data errors
    #[test]
    fn test_validate_round_0() {
        let mut round_data = get_valid_round_data();
        round_data.round = 0;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Round number must be greater than 0."));
    }

    #[test]
    fn test_validate_duplicate_pirate_id() {
        let mut round_data = get_valid_round_data();
        round_data.pirates[0][0] = round_data.pirates[1][0];
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Pirates must be unique."));
    }

    #[test]
    fn test_validate_pirate_id_zero() {
        let mut round_data = get_valid_round_data();
        round_data.pirates[0][0] = 0;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Pirate IDs must be between 1 and 20."));
    }

    #[test]
    fn test_validate_pirate_id_21() {
        let mut round_data = get_valid_round_data();
        round_data.pirates[0][0] = 21;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Pirate IDs must be between 1 and 20."));
    }

    #[test]
    fn test_validate_current_odds_first_not_1() {
        let mut round_data = get_valid_round_data();
        round_data.current_odds[0][0] = 2;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("First integer in each arena in odds must be 1."));
    }

    #[test]
    fn test_validate_current_odds_lt() {
        let mut round_data = get_valid_round_data();
        round_data.current_odds[0][1] = 1;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Odds must be between 2 and 13."));
    }

    #[test]
    fn test_validate_current_odds_gt() {
        let mut round_data = get_valid_round_data();
        round_data.current_odds[0][1] = 14;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Odds must be between 2 and 13."));
    }

    #[test]
    fn test_validate_opening_odds_first_not_1() {
        let mut round_data = get_valid_round_data();
        round_data.opening_odds[0][0] = 2;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("First integer in each arena in odds must be 1."));
    }

    #[test]
    fn test_validate_opening_odds_lt() {
        let mut round_data = get_valid_round_data();
        round_data.opening_odds[0][1] = 1;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Odds must be between 2 and 13."));
    }

    #[test]
    fn test_validate_opening_odds_gt() {
        let mut round_data = get_valid_round_data();
        round_data.opening_odds[0][1] = 14;
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Odds must be between 2 and 13."));
    }

    #[test]
    fn test_validate_foods_value_lt() {
        let mut round_data = get_valid_round_data();
        let mut foods = round_data.foods.unwrap();
        foods[0][0] = 0;
        round_data.foods = Some(foods);
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Food integers must be between 1 and 40."));
    }

    #[test]
    fn test_validate_foods_value_gt() {
        let mut round_data = get_valid_round_data();
        let mut foods = round_data.foods.unwrap();
        foods[0][0] = 41;
        round_data.foods = Some(foods);
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Food integers must be between 1 and 40."));
    }

    #[test]
    fn test_validate_winners_mixed() {
        let mut round_data = get_valid_round_data();
        round_data.winners = Some([1, 2, 3, 4, 0]);
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Winners must either be all 0, or all 1-4."));
    }

    #[test]
    fn test_validate_start_timestamp_malformed() {
        let mut round_data = get_valid_round_data();
        round_data.start = Some("not-a-timestamp".to_string());
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("invalid timestamp"));
    }

    #[test]
    fn test_validate_changes_timestamp_malformed() {
        let mut round_data = get_valid_round_data();
        let mut changes = round_data.changes.clone().unwrap();
        changes[0].t = "not-a-timestamp".to_string();
        round_data.changes = Some(changes);
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("invalid timestamp"));
    }

    #[test]
    fn test_validate_timestamp_field_malformed() {
        let mut round_data = get_valid_round_data();
        round_data.timestamp = Some("not-a-timestamp".to_string());
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("invalid timestamp"));
    }

    #[test]
    fn test_validate_last_change_timestamp_malformed() {
        let mut round_data = get_valid_round_data();
        round_data.last_change = Some("not-a-timestamp".to_string());
        let result = NeoFoodClub::new(round_data, None, None, None);
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("invalid timestamp"));
    }

    #[test]
    fn test_modifier_apply_dst_ambiguous_custom_time_returns_err() {
        let mut round_data = get_valid_round_data();
        // 2026-03-08T20:00:00+00:00 is 2026-03-08 (noon) in Pacific time, the date of
        // that year's spring-forward DST transition, so 02:30 local time never occurs.
        round_data.start = Some("2026-03-08T20:00:00+00:00".to_string());
        let modifier = Modifier::new(
            0,
            None,
            Some(chrono::NaiveTime::from_hms_opt(2, 30, 0).unwrap()),
        )
        .unwrap();
        let result = NeoFoodClub::new(round_data, None, None, Some(modifier));
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("ambiguous or invalid due to a DST transition"));
    }

    #[test]
    fn test_from_url_invalid_modifier_custom_odds() {
        // Modifier's fields are all `pub`, so a caller can construct one with invalid
        // custom_odds directly (bypassing Modifier::new's validation), reaching from_url's
        // own re-validation of the merged modifier.
        let bad_modifier = Modifier {
            value: 0,
            custom_odds: Some(HashMap::from([(1, 20)])),
            custom_time: None,
        };
        let result = NeoFoodClub::from_url(ROUND_DATA_URL, None, None, Some(bad_modifier));
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid odds"));
    }
    // endregion
}
