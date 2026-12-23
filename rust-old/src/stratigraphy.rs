//! Sequence stratigraphy — systems tracts, sea-level cycles, accommodation
//! space, and facies relationships governed by Walther's Law.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

// ---------------------------------------------------------------------------
// Enums
// ---------------------------------------------------------------------------

/// Systems tract classification within a depositional sequence.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let st = SeaLevelCycle::classify_systems_tract(0.8);
/// assert_eq!(st, SystemsTract::LowstandST);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SystemsTract {
    /// Lowstand systems tract — deposited during sea-level lowstand.
    LowstandST,
    /// Transgressive systems tract — deposited during rising sea level.
    TransgressiveST,
    /// Highstand systems tract — deposited during sea-level highstand.
    HighstandST,
    /// Falling-stage systems tract — deposited during forced regression.
    FallingStageST,
}

/// Depositional environment classification.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let env = DepositionalEnvironment::Shoreface;
/// let adj = WalthersLaw::lateral_equivalent(env);
/// assert!(adj.contains(&DepositionalEnvironment::Shelf));
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DepositionalEnvironment {
    /// River-dominated continental setting.
    Fluvial,
    /// Delta front and delta plain.
    Deltaic,
    /// Wave-dominated nearshore zone above fair-weather wave base.
    Shoreface,
    /// Continental shelf between fair-weather and storm wave base.
    Shelf,
    /// Deep-water setting below storm wave base.
    DeepMarine,
    /// Lake-dominated continental setting.
    Lacustrine,
    /// Wind-dominated continental setting.
    Eolian,
    /// Glacially-dominated setting.
    Glacial,
}

// ---------------------------------------------------------------------------
// SeaLevelCycle
// ---------------------------------------------------------------------------

/// Sinusoidal model of a eustatic sea-level cycle.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let cycle = SeaLevelCycle {
///     amplitude_m: 50.0,
///     period_years: 100_000.0,
/// };
/// let level = cycle.sea_level_at(25_000.0);
/// assert!((level - 50.0).abs() < 1e-10);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeaLevelCycle {
    /// Half the peak-to-trough range of the cycle (metres).
    pub amplitude_m: f64,
    /// Duration of one full cycle (years).
    pub period_years: f64,
}

impl SeaLevelCycle {
    /// Sea-level position at a given time (years) relative to the cycle start.
    ///
    /// Returns the elevation in metres as a sinusoidal function:
    /// `amplitude * sin(2 * PI * time / period)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let cycle = SeaLevelCycle {
    ///     amplitude_m: 30.0,
    ///     period_years: 40_000.0,
    /// };
    /// let level = cycle.sea_level_at(0.0);
    /// assert!(level.abs() < 1e-10);
    /// ```
    #[must_use]
    pub fn sea_level_at(&self, time_years: f64) -> f64 {
        self.amplitude_m * (2.0 * PI * time_years / self.period_years).sin()
    }

    /// Classify the systems tract for a given phase within the cycle, using
    /// the same phase convention as [`SeaLevelCycle::sea_level_at`]:
    /// phase = time / period, sea level = A·sin(2π·phase). Phases outside
    /// 0–1 wrap around.
    ///
    /// | Phase range | Sea level | Systems tract |
    /// |-------------|-----------|---------------|
    /// | 0.25 – 0.75 | falling from highstand peak to lowstand trough | Falling stage |
    /// | 0.75 – 0.875 | early, slow rise from the trough | Lowstand |
    /// | 0.875 – 0.125 | fastest rise (rate > cos 45° ≈ 71 % of peak) | Transgressive |
    /// | 0.125 – 0.25 | late, decelerating rise to the peak | Highstand |
    ///
    /// This idealises the Hunt & Tucker (1992) / Catuneanu (2006) tracts
    /// for a sinusoidal eustatic curve and constant supply; real tract
    /// boundaries depend on the rate of rise relative to sediment supply.
    /// NaN gives an unspecified tract.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let st = SeaLevelCycle::classify_systems_tract(0.0);
    /// assert_eq!(st, SystemsTract::TransgressiveST);
    /// assert_eq!(SeaLevelCycle::classify_systems_tract(0.5), SystemsTract::FallingStageST);
    /// assert_eq!(SeaLevelCycle::classify_systems_tract(1.2), SystemsTract::HighstandST);
    /// ```
    #[must_use]
    pub fn classify_systems_tract(phase: f64) -> SystemsTract {
        let p = phase.rem_euclid(1.0);
        if (0.25..0.75).contains(&p) {
            SystemsTract::FallingStageST
        } else if (0.75..0.875).contains(&p) {
            SystemsTract::LowstandST
        } else if (0.125..0.25).contains(&p) {
            SystemsTract::HighstandST
        } else {
            SystemsTract::TransgressiveST
        }
    }

    /// Systems tract being deposited at `time_years` in this cycle.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let cycle = SeaLevelCycle { amplitude_m: 50.0, period_years: 100_000.0 };
    /// // Sea level is falling from the peak at 25 kyr to the trough at 75 kyr
    /// assert_eq!(cycle.systems_tract_at(50_000.0), SystemsTract::FallingStageST);
    /// ```
    #[must_use]
    pub fn systems_tract_at(&self, time_years: f64) -> SystemsTract {
        Self::classify_systems_tract(time_years / self.period_years)
    }
}

// ---------------------------------------------------------------------------
// Free functions
// ---------------------------------------------------------------------------

/// Change in accommodation space (metres) from a sea-level change and
/// tectonic subsidence over the same interval.
///
/// `accommodation = sea_level_change + subsidence`
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let acc = accommodation_space(10.0, 5.0);
/// assert!((acc - 15.0).abs() < 1e-10);
/// ```
#[must_use]
pub fn accommodation_space(sea_level_change_m: f64, subsidence_m: f64) -> f64 {
    sea_level_change_m + subsidence_m
}

/// Accommodation-to-sediment-supply ratio (A/S).
///
/// - A/S > 1 → basin is underfilled (accommodation exceeds supply).
/// - A/S < 1 → basin is overfilled (supply exceeds accommodation).
/// - A/S = 1 → balanced fill.
///
/// Returns ±∞ when `sediment_supply` is zero (NaN if both are zero),
/// following IEEE division.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let ratio = sediment_supply_ratio(100.0, 50.0);
/// assert!((ratio - 2.0).abs() < 1e-10);
/// ```
#[must_use]
pub fn sediment_supply_ratio(accommodation: f64, sediment_supply: f64) -> f64 {
    accommodation / sediment_supply
}

// ---------------------------------------------------------------------------
// Walther's Law
// ---------------------------------------------------------------------------

/// Walther's Law helper: facies that occur in conformable vertical succession
/// also occur in laterally adjacent environments.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let adj = WalthersLaw::lateral_equivalent(DepositionalEnvironment::Shelf);
/// assert!(adj.contains(&DepositionalEnvironment::DeepMarine));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WalthersLaw;

impl WalthersLaw {
    /// Return the set of depositional environments laterally adjacent to the
    /// given environment (including the environment itself).
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let adj = WalthersLaw::lateral_equivalent(DepositionalEnvironment::Shoreface);
    /// assert!(adj.contains(&DepositionalEnvironment::Deltaic));
    /// assert!(adj.contains(&DepositionalEnvironment::Shelf));
    /// ```
    #[must_use]
    pub fn lateral_equivalent(
        environment: DepositionalEnvironment,
    ) -> Vec<DepositionalEnvironment> {
        use DepositionalEnvironment::*;
        match environment {
            Fluvial => vec![Fluvial, Deltaic, Eolian, Lacustrine, Glacial],
            Deltaic => vec![Fluvial, Deltaic, Shoreface, Shelf, Lacustrine],
            Shoreface => vec![Deltaic, Shoreface, Shelf, Eolian],
            Shelf => vec![Deltaic, Shoreface, Shelf, DeepMarine, Glacial],
            DeepMarine => vec![Shelf, DeepMarine],
            Lacustrine => vec![Fluvial, Deltaic, Lacustrine, Glacial],
            Eolian => vec![Fluvial, Shoreface, Eolian],
            // Proglacial outwash and lakes; glaciomarine shelves
            Glacial => vec![Glacial, Fluvial, Lacustrine, Shelf],
        }
    }
}

// ---------------------------------------------------------------------------
// ParasequenceBoundary
// ---------------------------------------------------------------------------

/// A parasequence boundary marking a marine flooding surface or equivalent.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let boundary = ParasequenceBoundary {
///     depth_m: 123.4,
///     age_ma: 65.5,
///     flooding_surface: true,
/// };
/// assert!(boundary.flooding_surface);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParasequenceBoundary {
    /// Depth of the boundary below a reference datum (metres).
    pub depth_m: f64,
    /// Age of the boundary (millions of years before present).
    pub age_ma: f64,
    /// Whether this boundary is a marine flooding surface.
    pub flooding_surface: bool,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // -- SeaLevelCycle ------------------------------------------------------

    #[test]
    fn sea_level_at_zero_time_is_zero() {
        let cycle = SeaLevelCycle {
            amplitude_m: 50.0,
            period_years: 100_000.0,
        };
        let level = cycle.sea_level_at(0.0);
        assert!(level.abs() < 1e-10, "expected ~0, got {level}");
    }

    #[test]
    fn sea_level_peak_at_quarter_period() {
        let cycle = SeaLevelCycle {
            amplitude_m: 50.0,
            period_years: 100_000.0,
        };
        let level = cycle.sea_level_at(25_000.0);
        assert!((level - 50.0).abs() < 1e-10, "expected 50, got {level}");
    }

    #[test]
    fn sea_level_trough_at_three_quarter_period() {
        let cycle = SeaLevelCycle {
            amplitude_m: 50.0,
            period_years: 100_000.0,
        };
        let level = cycle.sea_level_at(75_000.0);
        assert!((level + 50.0).abs() < 1e-10, "expected -50, got {level}");
    }

    #[test]
    fn sea_level_full_period_returns_to_zero() {
        let cycle = SeaLevelCycle {
            amplitude_m: 30.0,
            period_years: 40_000.0,
        };
        let level = cycle.sea_level_at(40_000.0);
        assert!(level.abs() < 1e-10, "expected ~0, got {level}");
    }

    // -- Systems tract classification --------------------------------------

    #[test]
    fn systems_tracts_follow_sea_level_curve() {
        use SystemsTract::*;
        for (phase, tract) in [
            (0.0, TransgressiveST),
            (0.1, TransgressiveST),
            (0.124, TransgressiveST),
            (0.125, HighstandST),
            (0.24, HighstandST),
            (0.25, FallingStageST),
            (0.5, FallingStageST),
            (0.74, FallingStageST),
            (0.75, LowstandST),
            (0.85, LowstandST),
            (0.875, TransgressiveST),
            (0.99, TransgressiveST),
            // wraps
            (1.3, FallingStageST),
            (-0.1, TransgressiveST),
            (-0.2, LowstandST),
        ] {
            assert_eq!(
                SeaLevelCycle::classify_systems_tract(phase),
                tract,
                "phase {phase}"
            );
        }
    }

    #[test]
    fn falling_stage_exactly_when_sea_level_falls() {
        let cycle = SeaLevelCycle {
            amplitude_m: 40.0,
            period_years: 100_000.0,
        };
        let mut t = 500.0;
        while t < 200_000.0 {
            let falling = cycle.sea_level_at(t + 1.0) < cycle.sea_level_at(t);
            let fsst = cycle.systems_tract_at(t) == SystemsTract::FallingStageST;
            assert_eq!(falling, fsst, "t = {t}");
            t += 1000.0;
        }
    }

    // -- Accommodation space -----------------------------------------------

    #[test]
    fn accommodation_positive_values() {
        let acc = accommodation_space(10.0, 5.0);
        assert!((acc - 15.0).abs() < 1e-10);
    }

    #[test]
    fn accommodation_negative_sea_level() {
        let acc = accommodation_space(-3.0, 8.0);
        assert!((acc - 5.0).abs() < 1e-10);
    }

    // -- A/S ratio ---------------------------------------------------------

    #[test]
    fn as_ratio_underfilled() {
        let ratio = sediment_supply_ratio(100.0, 50.0);
        assert!((ratio - 2.0).abs() < 1e-10, "expected 2.0, got {ratio}");
    }

    #[test]
    fn as_ratio_overfilled() {
        let ratio = sediment_supply_ratio(30.0, 60.0);
        assert!((ratio - 0.5).abs() < 1e-10, "expected 0.5, got {ratio}");
    }

    #[test]
    fn as_ratio_zero_supply_is_infinite_not_panic() {
        assert_eq!(sediment_supply_ratio(10.0, 0.0), f64::INFINITY);
        assert_eq!(sediment_supply_ratio(-10.0, 0.0), f64::NEG_INFINITY);
        assert!(sediment_supply_ratio(0.0, 0.0).is_nan());
    }

    // -- Walther's Law -----------------------------------------------------

    #[test]
    fn walthers_law_shoreface_adjacency() {
        let adj = WalthersLaw::lateral_equivalent(DepositionalEnvironment::Shoreface);
        assert!(adj.contains(&DepositionalEnvironment::Deltaic));
        assert!(adj.contains(&DepositionalEnvironment::Shoreface));
        assert!(adj.contains(&DepositionalEnvironment::Shelf));
        assert!(!adj.contains(&DepositionalEnvironment::DeepMarine));
    }

    #[test]
    fn walthers_law_deep_marine_adjacency() {
        let adj = WalthersLaw::lateral_equivalent(DepositionalEnvironment::DeepMarine);
        assert!(adj.contains(&DepositionalEnvironment::Shelf));
        assert!(adj.contains(&DepositionalEnvironment::DeepMarine));
        assert_eq!(adj.len(), 2);
    }

    #[test]
    fn walthers_law_glacial_adjacency() {
        let adj = WalthersLaw::lateral_equivalent(DepositionalEnvironment::Glacial);
        assert!(adj.contains(&DepositionalEnvironment::Glacial));
        assert!(adj.contains(&DepositionalEnvironment::Fluvial));
        assert!(adj.contains(&DepositionalEnvironment::Lacustrine));
    }

    // -- Serialization round-trip ------------------------------------------

    #[test]
    fn parasequence_boundary_serde_roundtrip() {
        let boundary = ParasequenceBoundary {
            depth_m: 123.4,
            age_ma: 65.5,
            flooding_surface: true,
        };
        let json = serde_json::to_string(&boundary).unwrap();
        let back: ParasequenceBoundary = serde_json::from_str(&json).unwrap();
        assert!((back.depth_m - 123.4).abs() < 1e-10);
        assert!((back.age_ma - 65.5).abs() < 1e-10);
        assert!(back.flooding_surface);
    }

    #[test]
    fn walther_adjacency_is_symmetric() {
        use DepositionalEnvironment::*;
        let all = [
            Fluvial, Deltaic, Shoreface, Shelf, DeepMarine, Lacustrine, Eolian, Glacial,
        ];
        for a in &all {
            let adj = WalthersLaw::lateral_equivalent(a.clone());
            assert!(adj.contains(a), "{a:?} adjacent to itself");
            for b in &adj {
                assert!(
                    WalthersLaw::lateral_equivalent(b.clone()).contains(a),
                    "{a:?} lists {b:?} but not vice versa"
                );
            }
        }
    }

    #[test]
    fn stratigraphy_serde_roundtrip() {
        for t in [
            SystemsTract::LowstandST,
            SystemsTract::TransgressiveST,
            SystemsTract::HighstandST,
            SystemsTract::FallingStageST,
        ] {
            let back: SystemsTract =
                serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
            assert_eq!(t, back);
        }
        for e in [
            DepositionalEnvironment::Eolian,
            DepositionalEnvironment::Glacial,
        ] {
            let back: DepositionalEnvironment =
                serde_json::from_str(&serde_json::to_string(&e).unwrap()).unwrap();
            assert_eq!(e, back);
        }
        let back: WalthersLaw =
            serde_json::from_str(&serde_json::to_string(&WalthersLaw).unwrap()).unwrap();
        assert_eq!(back, WalthersLaw);
    }
}
