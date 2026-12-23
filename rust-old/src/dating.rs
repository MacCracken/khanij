//! Radiometric dating — age calculations from radioactive decay of isotope
//! systems (U-Pb, K-Ar, Rb-Sr, C-14).

use serde::{Deserialize, Serialize};

/// Radioactive decay: remaining parent fraction after time `t`.
///
/// N(t) = N₀ · e^(-λt)
///
/// - `decay_constant`: λ in yr⁻¹
/// - `time_years`: elapsed time in years
///
/// Returns fraction of parent remaining (0.0-1.0).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let lambda = IsotopeSystem::C14.decay_constant();
/// let frac = parent_remaining(lambda, half_life(lambda));
/// assert!((frac - 0.5).abs() < 0.001);
/// ```
#[must_use]
pub fn parent_remaining(decay_constant: f64, time_years: f64) -> f64 {
    (-decay_constant * time_years).exp()
}

/// Age from parent/daughter ratio.
///
/// t = (1/λ) · ln(1 + D*/P)
///
/// - `decay_constant`: λ in yr⁻¹
/// - `daughter_parent_ratio`: D*/P (radiogenic daughter / remaining parent)
///
/// Returns age in years, or `None` for a non-positive or non-finite λ or a
/// negative or non-finite ratio. For a branched decay such as ⁴⁰K → ⁴⁰Ar
/// use [`IsotopeSystem::age`], which applies the branching fraction.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let lambda = decay_constant(5730.0);
/// let age = age_from_ratio(lambda, 1.0).unwrap();
/// assert!((age - 5730.0).abs() < 10.0); // D/P = 1 means one half-life
/// ```
#[must_use]
pub fn age_from_ratio(decay_constant: f64, daughter_parent_ratio: f64) -> Option<f64> {
    if !(decay_constant > 0.0 && decay_constant.is_finite())
        || !(daughter_parent_ratio >= 0.0 && daughter_parent_ratio.is_finite())
    {
        return None;
    }
    Some((1.0 + daughter_parent_ratio).ln() / decay_constant)
}

/// Half-life from decay constant: t½ = ln(2) / λ
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let t = half_life(1.2097e-4);
/// assert!((t - 5730.0).abs() < 5.0);
/// ```
#[must_use]
pub fn half_life(decay_constant: f64) -> f64 {
    std::f64::consts::LN_2 / decay_constant
}

/// Decay constant from half-life: λ = ln(2) / t½
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let lambda = decay_constant(5730.0);
/// let recovered = half_life(lambda);
/// assert!((recovered - 5730.0).abs() < 0.01);
/// ```
#[must_use]
pub fn decay_constant(half_life_years: f64) -> f64 {
    std::f64::consts::LN_2 / half_life_years
}

// ---------------------------------------------------------------------------
// Isotope systems
// ---------------------------------------------------------------------------

/// Total ⁴⁰K decay constant (yr⁻¹), Steiger & Jäger (1977).
pub const K40_LAMBDA_TOTAL: f64 = 5.543e-10;

/// Partial ⁴⁰K decay constant for electron capture to ⁴⁰Ar (yr⁻¹, λₑ + λₑ′),
/// Steiger & Jäger (1977).
pub const K40_LAMBDA_EC_AR: f64 = 0.581e-10;

/// Libby mean life of ¹⁴C (years), 5568 yr / ln 2, used for conventional
/// radiocarbon ages (Stuiver & Polach 1977).
pub const C14_LIBBY_MEAN_LIFE: f64 = 8033.0;

/// Common radiometric dating isotope system.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let sys = IsotopeSystem::U238Pb206;
/// let t = sys.half_life_years();
/// assert!((t - 4.468e9).abs() < 0.01e9);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum IsotopeSystem {
    /// ²³⁸U → ²⁰⁶Pb (t½ = 4.468 Ga)
    U238Pb206,
    /// ²³⁵U → ²⁰⁷Pb (t½ = 0.7038 Ga)
    U235Pb207,
    /// ⁴⁰K → ⁴⁰Ar (total λ = 5.543 × 10⁻¹⁰ yr⁻¹, t½ = 1.2505 Ga, of which
    /// 10.48 % is electron capture to ⁴⁰Ar; Steiger & Jäger 1977)
    K40Ar40,
    /// ⁸⁷Rb → ⁸⁷Sr (λ = 1.3972 × 10⁻¹¹ yr⁻¹, t½ = 49.61 Ga; Villa et al. 2015,
    /// IUPAC-IUGS)
    Rb87Sr87,
    /// ¹⁴C → ¹⁴N (t½ = 5730 yr)
    C14,
    /// ¹⁴⁷Sm → ¹⁴³Nd (t½ = 106.0 Ga)
    Sm147Nd143,
    /// ¹⁷⁶Lu → ¹⁷⁶Hf (t½ = 37.1 Ga)
    Lu176Hf176,
}

impl IsotopeSystem {
    /// Decay constant λ in yr⁻¹.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let lambda = IsotopeSystem::C14.decay_constant();
    /// assert!((lambda - 1.2097e-4).abs() < 1e-7);
    /// ```
    #[must_use]
    pub fn decay_constant(&self) -> f64 {
        match self {
            Self::U238Pb206 => 1.55125e-10,
            Self::U235Pb207 => 9.8485e-10,
            Self::K40Ar40 => K40_LAMBDA_TOTAL,
            Self::Rb87Sr87 => 1.3972e-11,
            Self::C14 => 1.2097e-4,
            Self::Sm147Nd143 => 6.54e-12,
            Self::Lu176Hf176 => 1.867e-11,
        }
    }

    /// Half-life in years.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let t = IsotopeSystem::C14.half_life_years();
    /// assert!((t - 5730.0).abs() < 5.0);
    /// ```
    #[must_use]
    pub fn half_life_years(&self) -> f64 {
        half_life(self.decay_constant())
    }

    /// Useful age range (approximate, in years).
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let (min, max) = IsotopeSystem::C14.useful_range();
    /// assert!(min < max);
    /// assert!((max - 50_000.0).abs() < 1.0);
    /// ```
    #[must_use]
    pub fn useful_range(&self) -> (f64, f64) {
        match self {
            Self::C14 => (100.0, 50_000.0),
            Self::K40Ar40 => (100_000.0, 4.6e9),
            Self::U238Pb206 => (1e6, 4.6e9),
            Self::U235Pb207 => (1e6, 4.6e9),
            Self::Rb87Sr87 => (10e6, 4.6e9),
            Self::Sm147Nd143 => (100e6, 4.6e9),
            Self::Lu176Hf176 => (100e6, 4.6e9),
        }
    }

    /// Fraction of parent decays that produce the measured daughter: λ_d/λ.
    ///
    /// 1 for single-branch systems; for ⁴⁰K → ⁴⁰Ar it is λₑ/λ = 0.581/5.543
    /// = 0.1048, since 89.5 % of ⁴⁰K decays to ⁴⁰Ca instead.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// assert!((IsotopeSystem::K40Ar40.branching_fraction() - 0.1048).abs() < 1e-4);
    /// assert_eq!(IsotopeSystem::U238Pb206.branching_fraction(), 1.0);
    /// ```
    #[must_use]
    #[inline]
    pub fn branching_fraction(&self) -> f64 {
        match self {
            Self::K40Ar40 => K40_LAMBDA_EC_AR / K40_LAMBDA_TOTAL,
            _ => 1.0,
        }
    }

    /// Calculate age from the radiogenic daughter / remaining parent ratio.
    ///
    /// t = (1/λ)·ln(1 + (λ/λ_d)·D*/P), where λ_d/λ is
    /// [`branching_fraction`](Self::branching_fraction); for K-Ar this is
    /// the standard t = (1/λ)·ln(1 + (λ/λₑ)·⁴⁰Ar*/⁴⁰K).
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let sys = IsotopeSystem::Rb87Sr87;
    /// let age = sys.age(0.01).unwrap();
    /// assert!(age > 0.0);
    /// // A 100 Ma sample has ⁴⁰Ar*/⁴⁰K = 0.005974
    /// let t = IsotopeSystem::K40Ar40.age(0.005974).unwrap();
    /// assert!((t / 1e6 - 100.0).abs() < 0.1);
    /// ```
    #[must_use]
    pub fn age(&self, daughter_parent_ratio: f64) -> Option<f64> {
        age_from_ratio(
            self.decay_constant(),
            daughter_parent_ratio / self.branching_fraction(),
        )
    }
}

// ---------------------------------------------------------------------------
// Carbon-14 specific
// ---------------------------------------------------------------------------

/// Carbon-14 decay age from fraction of modern carbon remaining.
///
/// t = -t½/ln(2) × ln(F)  where F = C14_sample / C14_modern
///
/// Uses the physical (Cambridge) half-life, 5730 yr, so it is the elapsed
/// decay time. It is neither a conventional radiocarbon age (which by
/// convention uses the Libby half-life 5568 yr: see
/// [`c14_conventional_age`]) nor a calibrated calendar age.
///
/// - `fraction_modern`: ratio of sample ¹⁴C to modern ¹⁴C (0.0-1.0)
///
/// Returns age in years, or `None` if fraction is outside (0, 1] or NaN.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let age = c14_age(0.5).unwrap();
/// assert!((age - 5730.0).abs() < 10.0); // half modern = one half-life
/// assert!(c14_age(0.0).is_none());
/// ```
#[must_use]
pub fn c14_age(fraction_modern: f64) -> Option<f64> {
    if !(fraction_modern > 0.0 && fraction_modern <= 1.0) {
        return None;
    }
    let lambda = IsotopeSystem::C14.decay_constant();
    Some(-fraction_modern.ln() / lambda)
}

/// Conventional radiocarbon age (years BP) from fraction modern:
/// t = −8033 · ln F (Stuiver & Polach 1977).
///
/// This is the quantity radiocarbon labs report; it uses the Libby half-life
/// (5568 yr) by convention and must be calibrated (e.g. IntCal20) to give a
/// calendar age.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let age = c14_conventional_age(0.5).unwrap();
/// assert!((age - 5568.0).abs() < 1.0);
/// assert!(c14_conventional_age(1.2).is_none());
/// ```
#[must_use]
pub fn c14_conventional_age(fraction_modern: f64) -> Option<f64> {
    if !(fraction_modern > 0.0 && fraction_modern <= 1.0) {
        return None;
    }
    Some(-C14_LIBBY_MEAN_LIFE * fraction_modern.ln())
}

/// Fraction of modern ¹⁴C remaining at a given age.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let frac = c14_fraction_remaining(5730.0);
/// assert!((frac - 0.5).abs() < 0.01);
/// ```
#[must_use]
pub fn c14_fraction_remaining(age_years: f64) -> f64 {
    parent_remaining(IsotopeSystem::C14.decay_constant(), age_years)
}

// ---------------------------------------------------------------------------
// Isochron dating
// ---------------------------------------------------------------------------

/// A single data point for isochron plotting.
///
/// For Rb-Sr: x = ⁸⁷Rb/⁸⁶Sr, y = ⁸⁷Sr/⁸⁶Sr
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let pt = IsochronPoint { x: 0.5, y: 0.710 };
/// assert!((pt.x - 0.5).abs() < f64::EPSILON);
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct IsochronPoint {
    pub x: f64, // parent/stable ratio
    pub y: f64, // daughter/stable ratio
}

/// Compute an isochron age from a set of data points using linear regression.
///
/// The slope of the isochron line = (λ_d/λ)·(e^(λt) − 1), so
/// t = ln(1 + slope·λ/λ_d) / λ (λ_d/λ is the system's
/// [`branching_fraction`](IsotopeSystem::branching_fraction), 1 except for
/// K-Ar). The line is an ordinary least-squares fit with centred sums
/// (geochronology labs use error-weighted York regression; this fit takes
/// no uncertainties).
///
/// Returns `(age_years, initial_ratio)`, or `None` with fewer than two
/// points, any non-finite coordinate, x values that do not spread (a
/// vertical line), or a negative slope.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let sys = IsotopeSystem::Rb87Sr87;
/// let pts = vec![
///     IsochronPoint { x: 0.1, y: 0.705 },
///     IsochronPoint { x: 1.0, y: 0.718 },
/// ];
/// let (age, init) = isochron_age(sys, &pts).unwrap();
/// assert!(age > 0.0);
/// assert!(init > 0.0);
/// ```
#[must_use]
pub fn isochron_age(system: IsotopeSystem, points: &[IsochronPoint]) -> Option<(f64, f64)> {
    if points.len() < 2 || points.iter().any(|p| !(p.x.is_finite() && p.y.is_finite())) {
        return None;
    }
    let n = points.len() as f64;
    let mean_x = points.iter().map(|p| p.x).sum::<f64>() / n;
    let mean_y = points.iter().map(|p| p.y).sum::<f64>() / n;
    let (mut sxx, mut sxy, mut sum_x2) = (0.0, 0.0, 0.0);
    for p in points {
        let dx = p.x - mean_x;
        sxx += dx * dx;
        sxy += dx * (p.y - mean_y);
        sum_x2 += p.x * p.x;
    }
    // Centred sums avoid the cancellation of n·Σx² − (Σx)²; the spread must
    // be significant relative to the magnitude of x, not just above ε.
    if sxx <= 1e-12 * sum_x2 || sxx == 0.0 {
        return None;
    }

    let slope = sxy / sxx;
    let intercept = mean_y - slope * mean_x;
    if !(slope >= 0.0 && slope.is_finite()) {
        return None;
    }

    let age = (slope / system.branching_fraction()).ln_1p() / system.decay_constant();
    Some((age, intercept))
}

// ---------------------------------------------------------------------------
// Closure temperature
// ---------------------------------------------------------------------------

/// Approximate closure temperature for common mineral-system pairs (°C).
///
/// Closure temperature is the temperature below which the system becomes
/// closed to diffusive loss of daughter isotopes.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let tc = closure_temperature(IsotopeSystem::U238Pb206, "zircon");
/// assert_eq!(tc, Some(900.0));
/// assert!(closure_temperature(IsotopeSystem::C14, "quartz").is_none());
/// ```
#[must_use]
pub fn closure_temperature(system: IsotopeSystem, mineral: &str) -> Option<f64> {
    use IsotopeSystem::{K40Ar40, Lu176Hf176, Rb87Sr87, Sm147Nd143, U235Pb207, U238Pb206};
    let is = |names: &[&str]| names.iter().any(|n| mineral.eq_ignore_ascii_case(n));
    const K_FELDSPAR: &[&str] = &[
        "feldspar",
        "k-feldspar",
        "orthoclase",
        "microcline",
        "sanidine",
    ];
    match system {
        K40Ar40 if is(&["hornblende"]) => Some(530.0),
        K40Ar40 if is(&["muscovite"]) => Some(350.0),
        K40Ar40 if is(&["biotite"]) => Some(310.0),
        K40Ar40 if is(K_FELDSPAR) => Some(150.0),
        // Both uranium chains share the host mineral's Pb diffusion.
        U238Pb206 | U235Pb207 if is(&["zircon"]) => Some(900.0),
        U238Pb206 | U235Pb207 if is(&["monazite"]) => Some(700.0),
        U238Pb206 | U235Pb207 if is(&["titanite", "sphene"]) => Some(600.0),
        U238Pb206 | U235Pb207 if is(&["apatite"]) => Some(450.0),
        Rb87Sr87 if is(&["muscovite"]) => Some(500.0),
        Rb87Sr87 if is(&["biotite"]) => Some(310.0),
        Rb87Sr87 if is(K_FELDSPAR) => Some(200.0),
        Sm147Nd143 | Lu176Hf176 if is(&["garnet"]) => Some(700.0),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c14_age_of_half_modern() {
        // At 50% modern, age should be one half-life (~5730 years)
        let age = c14_age(0.5).unwrap();
        assert!(
            (age - 5730.0).abs() < 10.0,
            "Half modern should give ~5730 yr, got {age}"
        );
    }

    #[test]
    fn c14_modern_sample_is_zero_age() {
        let age = c14_age(1.0).unwrap();
        assert!(age.abs() < 1.0);
    }

    #[test]
    fn c14_invalid_fraction() {
        assert!(c14_age(0.0).is_none());
        assert!(c14_age(-0.5).is_none());
        assert!(c14_age(1.5).is_none());
    }

    #[test]
    fn c14_roundtrip() {
        let age = 10_000.0;
        let fraction = c14_fraction_remaining(age);
        let recovered = c14_age(fraction).unwrap();
        assert!((recovered - age).abs() < 1.0);
    }

    #[test]
    fn u238_half_life() {
        let t = IsotopeSystem::U238Pb206.half_life_years();
        // Expected: ~4.468 Ga
        assert!(
            (t - 4.468e9).abs() < 0.01e9,
            "U-238 half-life should be ~4.468 Ga, got {t}"
        );
    }

    #[test]
    fn age_from_ratio_basic() {
        let system = IsotopeSystem::U238Pb206;
        // If D*/P = e^(λt) - 1 and t = 1 Ga:
        let t = 1.0e9;
        let ratio = (system.decay_constant() * t).exp() - 1.0;
        let recovered = system.age(ratio).unwrap();
        assert!(
            (recovered - t).abs() < 1e6,
            "Should recover 1 Ga, got {recovered}"
        );
    }

    #[test]
    fn parent_remaining_at_one_half_life() {
        let lambda = IsotopeSystem::C14.decay_constant();
        let t = half_life(lambda);
        let remaining = parent_remaining(lambda, t);
        assert!((remaining - 0.5).abs() < 0.001);
    }

    #[test]
    fn decay_constant_half_life_roundtrip() {
        let t_half = 5730.0;
        let lambda = decay_constant(t_half);
        let recovered = half_life(lambda);
        assert!((recovered - t_half).abs() < 0.01);
    }

    #[test]
    fn isochron_two_point() {
        let system = IsotopeSystem::Rb87Sr87;
        let t = 1.0e9;
        let slope = (system.decay_constant() * t).exp() - 1.0;
        let initial = 0.704; // initial ⁸⁷Sr/⁸⁶Sr

        let points = vec![
            IsochronPoint {
                x: 0.1,
                y: initial + slope * 0.1,
            },
            IsochronPoint {
                x: 1.0,
                y: initial + slope * 1.0,
            },
            IsochronPoint {
                x: 5.0,
                y: initial + slope * 5.0,
            },
        ];

        let (age, init) = isochron_age(system, &points).unwrap();
        assert!(
            (age - t).abs() < 1e7,
            "Isochron age should be ~1 Ga, got {age}"
        );
        assert!(
            (init - initial).abs() < 0.001,
            "Initial ratio should be ~0.704, got {init}"
        );
    }

    #[test]
    fn isochron_insufficient_data() {
        assert!(isochron_age(IsotopeSystem::Rb87Sr87, &[]).is_none());
        assert!(
            isochron_age(
                IsotopeSystem::Rb87Sr87,
                &[IsochronPoint { x: 1.0, y: 0.71 }]
            )
            .is_none()
        );
    }

    #[test]
    fn closure_temperature_zircon_u_pb() {
        let tc = closure_temperature(IsotopeSystem::U238Pb206, "zircon").unwrap();
        assert!((tc - 900.0).abs() < 1.0);
    }

    #[test]
    fn closure_temperature_biotite_k_ar() {
        let tc = closure_temperature(IsotopeSystem::K40Ar40, "biotite").unwrap();
        assert!((tc - 310.0).abs() < 1.0);
    }

    #[test]
    fn closure_temperature_unknown() {
        assert!(closure_temperature(IsotopeSystem::C14, "quartz").is_none());
    }

    #[test]
    fn all_systems_have_positive_half_life() {
        for sys in [
            IsotopeSystem::U238Pb206,
            IsotopeSystem::U235Pb207,
            IsotopeSystem::K40Ar40,
            IsotopeSystem::Rb87Sr87,
            IsotopeSystem::C14,
            IsotopeSystem::Sm147Nd143,
            IsotopeSystem::Lu176Hf176,
        ] {
            assert!(sys.half_life_years() > 0.0);
        }
    }

    #[test]
    fn useful_range_ordered() {
        for sys in [
            IsotopeSystem::U238Pb206,
            IsotopeSystem::C14,
            IsotopeSystem::K40Ar40,
        ] {
            let (min, max) = sys.useful_range();
            assert!(max > min);
        }
    }

    #[test]
    fn k_ar_age_uses_branching_ratio() {
        // ⁴⁰Ar*/⁴⁰K = (λe/λ)(e^(λt) − 1); 1.1.0 dropped λe/λ and returned
        // ~10.7 Ma for a 100 Ma sample.
        let sys = IsotopeSystem::K40Ar40;
        for t_ma in [1.0, 100.0, 1000.0, 3000.0] {
            let t = t_ma * 1e6;
            let ratio = sys.branching_fraction() * (K40_LAMBDA_TOTAL * t).exp_m1();
            let age = sys.age(ratio).unwrap();
            assert!((age - t).abs() / t < 1e-9, "{t_ma} Ma -> {}", age / 1e6);
        }
    }

    #[test]
    fn k_ar_isochron_uses_branching_ratio() {
        let t = 250e6;
        let slope = IsotopeSystem::K40Ar40.branching_fraction() * (K40_LAMBDA_TOTAL * t).exp_m1();
        let pts: Vec<_> = [0.0, 1000.0, 5000.0, 20000.0]
            .iter()
            .map(|&x| IsochronPoint {
                x,
                y: 295.5 + slope * x,
            })
            .collect();
        let (age, init) = isochron_age(IsotopeSystem::K40Ar40, &pts).unwrap();
        assert!((age - t).abs() / t < 1e-9);
        assert!((init - 295.5).abs() < 1e-6);
    }

    #[test]
    fn isochron_rejects_vertical_and_nan() {
        // 1.1.0 returned 48.8 Ga for all-equal x.
        let vertical: Vec<_> = [0.704, 0.705, 0.706]
            .iter()
            .map(|&y| IsochronPoint { x: 0.7, y })
            .collect();
        assert!(isochron_age(IsotopeSystem::Rb87Sr87, &vertical).is_none());
        let big: Vec<_> = [0.704, 0.705]
            .iter()
            .map(|&y| IsochronPoint { x: 1000.1, y })
            .collect();
        assert!(isochron_age(IsotopeSystem::Rb87Sr87, &big).is_none());
        let nan = [
            IsochronPoint { x: 0.1, y: 0.705 },
            IsochronPoint {
                x: f64::NAN,
                y: 0.71,
            },
        ];
        assert!(isochron_age(IsotopeSystem::Rb87Sr87, &nan).is_none());
    }

    #[test]
    fn isochron_recovers_known_rb_sr_age() {
        let sys = IsotopeSystem::Rb87Sr87;
        let t = 1.0e9;
        let slope = (sys.decay_constant() * t).exp_m1();
        let pts: Vec<_> = [0.1, 0.8, 2.5, 6.0]
            .iter()
            .map(|&x| IsochronPoint {
                x,
                y: 0.7035 + slope * x,
            })
            .collect();
        let (age, init) = isochron_age(sys, &pts).unwrap();
        assert!((age - t).abs() / t < 1e-9);
        assert!((init - 0.7035).abs() < 1e-12);
    }

    #[test]
    fn rb87_iugs_half_life() {
        let t = IsotopeSystem::Rb87Sr87.half_life_years();
        assert!((t / 1e9 - 49.61).abs() < 0.01, "{t}");
    }

    #[test]
    fn conventional_vs_decay_c14_age() {
        let f = 0.3;
        let conv = c14_conventional_age(f).unwrap();
        let decay = c14_age(f).unwrap();
        // Libby/Cambridge = 5568/5730
        assert!((conv / decay - 5568.0 / 5730.0).abs() < 2e-3);
        assert!(c14_conventional_age(f64::NAN).is_none());
        assert!(c14_age(f64::NAN).is_none());
    }

    #[test]
    fn age_from_ratio_rejects_non_finite() {
        assert!(age_from_ratio(1e-10, f64::NAN).is_none());
        assert!(age_from_ratio(f64::NAN, 0.1).is_none());
        assert!(age_from_ratio(1e-10, f64::INFINITY).is_none());
    }

    #[test]
    fn closure_temperature_both_u_chains_and_aliases() {
        assert_eq!(
            closure_temperature(IsotopeSystem::U235Pb207, "Monazite"),
            Some(700.0)
        );
        assert_eq!(
            closure_temperature(IsotopeSystem::U238Pb206, "sphene"),
            Some(600.0)
        );
        assert_eq!(
            closure_temperature(IsotopeSystem::K40Ar40, "K-feldspar"),
            Some(150.0)
        );
        assert_eq!(
            closure_temperature(IsotopeSystem::K40Ar40, "SANIDINE"),
            Some(150.0)
        );
        assert_eq!(
            closure_temperature(IsotopeSystem::Rb87Sr87, "orthoclase"),
            Some(200.0)
        );
        assert_eq!(closure_temperature(IsotopeSystem::C14, "zircon"), None);
    }

    #[test]
    fn isotope_system_serde_roundtrip() {
        for sys in [
            IsotopeSystem::U238Pb206,
            IsotopeSystem::U235Pb207,
            IsotopeSystem::K40Ar40,
            IsotopeSystem::Rb87Sr87,
            IsotopeSystem::C14,
            IsotopeSystem::Sm147Nd143,
            IsotopeSystem::Lu176Hf176,
        ] {
            let back: IsotopeSystem =
                serde_json::from_str(&serde_json::to_string(&sys).unwrap()).unwrap();
            assert_eq!(sys, back);
        }
    }
}
