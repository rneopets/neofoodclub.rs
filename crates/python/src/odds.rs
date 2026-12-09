use pyo3::prelude::*;

use crate::chance::Chance;

// The core Odds caches its payout distribution in a non-atomic OnceCell
// (!Sync). Mark the class unsendable so pyo3 rejects cross-thread sharing at
// runtime instead of allowing a data race, matching NeoFoodClub in nfc.rs.
#[pyclass(unsendable)]
pub struct Odds {
    inner: neofoodclub::odds::Odds,
}

impl From<neofoodclub::odds::Odds> for Odds {
    fn from(odds: neofoodclub::odds::Odds) -> Self {
        Odds { inner: odds }
    }
}

#[pymethods]
impl Odds {
    #[getter]
    fn best(&self) -> Chance {
        Chance::from(self.inner.best())
    }

    #[getter]
    fn bust(&self) -> Option<Chance> {
        self.inner.bust().map(Chance::from)
    }

    #[getter]
    fn most_likely_winner(&self) -> Option<Chance> {
        self.inner.most_likely_winner().map(Chance::from)
    }

    #[getter]
    fn partial_rate(&self) -> f64 {
        self.inner.partial_rate()
    }

    #[getter]
    fn chances(&self) -> Vec<Chance> {
        self.inner
            .chances()
            .iter()
            .map(|c| Chance::from(*c))
            .collect()
    }
}
