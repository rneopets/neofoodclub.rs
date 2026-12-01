use std::f64::consts::E;

use crate::arena::Arenas;

#[derive(Debug, Clone)]
pub struct MultinomialLogitModel;

impl MultinomialLogitModel {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(arenas: &Arenas) -> [[f64; 5]; 5] {
        make_probabilities(arenas)
    }
}

pub fn make_probabilities(arenas: &Arenas) -> [[f64; 5]; 5] {
    let mut probs = [[1.0, 0.0, 0.0, 0.0, 0.0]; 5];

    for arena in &arenas.arenas {
        let mut capabilities = [0.0; 5];
        for pirate in &arena.pirates {
            let pirate_index = pirate.index - 1;
            let pirate_id = pirate.id as usize - 1;
            let mut pirate_strength = LOGIT_INTERCEPTS[pirate_id];
            let favorite = pirate.pfa.unwrap_or(0);
            let allergy = pirate.nfa.unwrap_or(0);
            pirate_strength += LOGIT_PFA[pirate_id] * favorite as f64;
            pirate_strength += LOGIT_NFA[pirate_id] * allergy as f64;

            match pirate_index {
                1 => pirate_strength += LOGIT_IS_POS2[pirate_id],
                2 => pirate_strength += LOGIT_IS_POS3[pirate_id],
                3 => pirate_strength += LOGIT_IS_POS4[pirate_id],
                _ => (),
            }

            capabilities[pirate_index as usize + 1] = E.powf(pirate_strength);
            capabilities[0] += capabilities[pirate_index as usize + 1];
        }

        for pirate in &arena.pirates {
            probs[arena.id as usize][pirate.index as usize] =
                capabilities[pirate.index as usize] / capabilities[0];
        }
    }

    probs
}

// Retrained monthly by automation/final.py (see
// .github/workflows/update-logit-values.yml), which patches this block in
// place. Original methodology: https://github.com/arsdragonfly/neofoodclub

static LOGIT_INTERCEPTS: [f64; 20] = [
    -0.6028743995841739,
    -2.3614492822787874,
    -3.4785831018584883,
    -1.5152606720412165,
    -1.8303460761291275,
    -2.4559181506063212,
    -2.2476417529609174,
    -2.9116603623922046,
    -3.838323872276394,
    -3.573629443632675,
    -3.1865590736970373,
    -2.402627293459794,
    -1.750936373806797,
    -2.500878138988671,
    0.0,
    -1.2730354983243566,
    -1.1288542666269483,
    -2.2685256347620637,
    -0.5750813596179265,
    -1.5860638583672682,
];
static LOGIT_PFA: [f64; 20] = [
    0.15315552172326682,
    0.24830206525250204,
    0.2335830973150765,
    0.17909490487224897,
    0.25227463507011755,
    0.2986037572642404,
    0.2377382845358786,
    0.26553664766474006,
    0.3386841977663249,
    0.19346593759870423,
    0.16583118363076316,
    0.2283712274863657,
    0.23903277637610373,
    0.24158282650374285,
    0.26578133745924226,
    0.18572189858674448,
    0.15723538129867404,
    0.18392803892082638,
    0.2646926525733214,
    0.28416270489074835,
];
static LOGIT_NFA: [f64; 20] = [
    0.47335753792921437,
    0.31485866206466506,
    0.2868801052329751,
    0.5025993915050335,
    0.3809375226486275,
    0.3971333111860048,
    0.3174506090110591,
    0.3302407473820301,
    0.2435782246633997,
    0.33496488090190385,
    0.3856611098884884,
    0.45388489976701685,
    0.4634514099349514,
    0.3931704370308967,
    0.4944183212150531,
    0.4394545004118759,
    0.4814089024842133,
    0.4507319065383215,
    0.42250168931291415,
    0.37485118753565194,
];
static LOGIT_IS_POS2: [f64; 20] = [
    0.07054533911777768,
    0.01614002534856406,
    0.22574987090200785,
    0.3034001709202244,
    0.22428934770528794,
    0.17061490826681058,
    0.2950280761191648,
    0.14452917112157282,
    0.11571096842985933,
    0.5438170348923681,
    0.5647579543347069,
    0.3203262671628486,
    0.4009472347674263,
    0.1886649546616324,
    0.1626214001638495,
    0.08881802659096343,
    0.07557432430127634,
    0.4139493588766675,
    0.20899673084403295,
    0.09928793558117059,
];
static LOGIT_IS_POS3: [f64; 20] = [
    0.3705897709457802,
    0.394243825535131,
    0.626944333080466,
    0.6170215356922444,
    0.47857591505861785,
    0.3900707226481286,
    0.5297318106013149,
    0.28587090971035073,
    0.5488160839933016,
    0.8465995750811175,
    0.6133049384369135,
    0.6232234680010822,
    0.5613169473702004,
    0.4364969075451014,
    0.40133718552359515,
    0.398495330768251,
    0.24304487598246058,
    0.647628889504707,
    0.5113595769798366,
    0.5033409467532413,
];
static LOGIT_IS_POS4: [f64; 20] = [
    0.5832187109853312,
    0.611248750276002,
    0.8292392823155214,
    0.8931197538872018,
    0.7867609204797618,
    0.6803407753581489,
    0.8023848626408416,
    0.6966234677774464,
    0.9426439825713813,
    1.0621344904525492,
    1.0804674262853762,
    0.9796552416265835,
    0.9608239963050236,
    0.6922817834230459,
    0.5526327416502016,
    0.7317348483463897,
    0.5503732253583346,
    0.9631998519264349,
    0.6877153577347666,
    0.7487770065676801,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::round_data::RoundData;

    const EPSILON: f64 = 1e-9;

    // Real-world fixture round data (round 8765), reused from tests/integration_test.rs.
    const ROUND_DATA_JSON: &str = r#"{"foods":[[5,20,24,21,18,7,34,29,38,8],[26,24,20,36,33,40,5,13,8,25],[5,29,22,31,40,27,30,4,8,19],[35,19,36,5,12,37,6,3,29,30],[28,24,36,17,18,9,1,33,19,3]],"round":8765,"start":"2023-05-05T23:14:57+00:00","changes":null,"pirates":[[6,11,4,3],[14,15,2,9],[10,16,18,20],[1,12,13,5],[8,19,17,7]],"winners":null,"timestamp":"2023-05-06T23:14:20+00:00","lastChange":"2023-05-06T19:21:01+00:00","currentOdds":[[1,11,3,2,3],[1,13,2,7,13],[1,13,2,4,2],[1,2,10,6,6],[1,13,4,2,4]],"customOdds":null,"openingOdds":[[1,11,3,2,4],[1,13,2,5,13],[1,13,2,5,2],[1,2,8,5,5],[1,13,3,2,4]]}"#;

    fn make_arenas() -> Arenas {
        let round_data: RoundData = serde_json::from_str(ROUND_DATA_JSON).unwrap();
        Arenas::new(&round_data)
    }

    #[test]
    fn test_make_probabilities_bounds() {
        let arenas = make_arenas();
        let probs = make_probabilities(&arenas);
        for arena in probs.iter() {
            for &p in arena[1..5].iter() {
                assert!((0.0..=1.0).contains(&p), "probability out of bounds: {p}");
            }
        }
    }

    #[test]
    fn test_make_probabilities_sums_to_one_per_arena() {
        let arenas = make_arenas();
        let probs = make_probabilities(&arenas);
        for arena in probs.iter() {
            let sum: f64 = arena[1..5].iter().sum();
            assert!(
                (sum - 1.0).abs() < EPSILON,
                "arena probabilities did not sum to 1.0: {sum}"
            );
        }
    }

    #[test]
    fn test_multinomial_logit_model_new_matches_make_probabilities() {
        let arenas = make_arenas();
        let from_model = MultinomialLogitModel::new(&arenas);
        let expected = make_probabilities(&arenas);
        assert_eq!(from_model, expected);
    }

    #[test]
    fn test_make_probabilities_first_column_is_always_one() {
        let arenas = make_arenas();
        let probs = make_probabilities(&arenas);
        for arena in probs.iter() {
            assert_eq!(arena[0], 1.0);
        }
    }
}
