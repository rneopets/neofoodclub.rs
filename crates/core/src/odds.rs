use std::cell::OnceCell;

use crate::{
    chance::Chance,
    math::{binary_to_indices, build_chances_from_iter},
    nfc::NeoFoodClub,
};

#[derive(Debug, Clone)]
pub struct Odds {
    /// The inputs needed to build the payout distribution: pirate indices
    /// and odds for each bet in the set.
    bets: Vec<([u8; 5], u32)>,

    /// Win probabilities per arena, snapshotted at construction.
    probabilities: [[f64; 5]; 5],

    /// Amount of bets in the set.
    amount_of_bets: u32,

    /// The payout distribution, computed on first use. Every odds query
    /// goes through [`Odds::chances`], so bet factories that never touch
    /// odds never pay for the build.
    chances: OnceCell<Vec<Chance>>,
}

impl Odds {
    pub fn new(nfc: &NeoFoodClub, array_indices: &[usize]) -> Self {
        let data = nfc.round_dict_data();
        let bets: Vec<([u8; 5], u32)> = array_indices
            .iter()
            .map(|&index| (binary_to_indices(data.bins[index]), data.odds[index]))
            .collect();

        Self {
            bets,
            probabilities: nfc.probabilities(),
            amount_of_bets: array_indices.len() as u32,
            chances: OnceCell::new(),
        }
    }

    /// The Chance object with the highest probability among chances with a
    /// value above 0. Returns None when no chance has a value above 0
    /// (e.g. an empty bet set, where no payout region exists).
    pub fn most_likely_winner(&self) -> Option<Chance> {
        self.chances()
            .iter()
            .filter(|c| c.value > 0)
            .max_by(|a, b| a.probability.total_cmp(&b.probability))
            .copied()
    }

    /// The Chance object with the highest odds value.
    pub fn best(&self) -> Chance {
        *self
            .chances()
            .last()
            .expect("Chances vector should not be empty")
    }

    /// The Chance object for busting. Can be None if this bet set is bustproof.
    pub fn bust(&self) -> Option<Chance> {
        self.chances().first().filter(|c| c.value == 0).cloned()
    }

    /// The sum of probabilities where you'd make a partial return.
    pub fn partial_rate(&self) -> f64 {
        self.chances()
            .iter()
            .filter(|c| (1..self.amount_of_bets).contains(&c.value))
            .map(|c| c.probability)
            .sum()
    }

    /// Returns a reference to the vector of Chance objects, building the
    /// payout distribution on first call.
    pub fn chances(&self) -> &[Chance] {
        self.chances.get_or_init(|| {
            // Stream the pair vec straight into the chance builder: the old
            // unzip materialized two intermediate vecs (one allocation each)
            // per build, and the builder zips its two inputs anyway.
            build_chances_from_iter(
                self.bets.iter().map(|&(b, _)| b),
                self.bets.iter().map(|&(_, o)| o),
                self.probabilities,
            )
        })
    }
}
