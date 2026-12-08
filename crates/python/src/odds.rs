use pyo3::prelude::*;

use crate::chance::Chance;

#[pyclass]
pub struct Odds {
    inner: neofoodclub::odds::Odds,
}

// Safe under the GIL: pyclass methods run holding the GIL, so interior
// OnceCell access through this class is serialized, same reasoning as the
// `unsafe impl Sync` on `NeoFoodClub`.
unsafe impl Sync for Odds {}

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
