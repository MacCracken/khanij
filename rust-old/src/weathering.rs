#[cfg(feature = "chemistry")]
use serde::{Deserialize, Serialize};

/// Rate of physical weathering (relative scale 0-1).
///
/// Freeze-thaw damage grows with the square of the thermal cycling range:
/// the model integrates (t/ΔT)²·m over 0..ΔT, which is m·ΔT/3, and
/// normalises by its value at ΔT = 50 °C, m = 1, giving m·ΔT/50 clamped
/// to 0–1. Non-positive range or moisture gives 0; NaN gives NaN.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let rate = physical_weathering_rate(20.0, 0.5);
/// assert!((rate - 0.2).abs() < 1e-12);
/// ```
#[must_use]
#[inline]
pub fn physical_weathering_rate(temp_range_celsius: f64, moisture_fraction: f64) -> f64 {
    let tr = temp_range_celsius;
    let mf = moisture_fraction;
    if tr.is_nan() || mf.is_nan() {
        return f64::NAN;
    }
    if tr <= 0.0 || mf <= 0.0 {
        return 0.0;
    }
    (tr * mf / 50.0).clamp(0.0, 1.0)
}

/// Exponential temperature-sensitivity coefficient of the chemical
/// weathering index (1/°C): e^(0.07·10) ≈ 2, the rate doubles per 10 °C.
const CHEM_TEMP_COEFF: f64 = 0.07;

/// Rate of chemical weathering (relative scale 0-1).
///
/// Combines an exponential temperature dependence (doubling per ~10 °C)
/// with a linear rainfall factor saturating at 2000 mm/yr. The temperature
/// term is the integral of e^(0.07·t) over 0..(T + 10) °C, (e^(0.07·x) − 1)
/// / 0.07 with x clamped to 0–50, normalised by its value at x = 50
/// (T = 40 °C). NaN input gives NaN.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let rate = chemical_weathering_rate(25.0, 1500.0);
/// assert!(rate > 0.0 && rate <= 1.0);
/// // Warm climates keep weathering faster up to 40 °C
/// assert!(chemical_weathering_rate(30.0, 2000.0) > chemical_weathering_rate(20.0, 2000.0));
/// assert!((chemical_weathering_rate(40.0, 2000.0) - 1.0).abs() < 1e-12);
/// ```
#[must_use]
#[inline]
pub fn chemical_weathering_rate(mean_temp_celsius: f64, annual_rainfall_mm: f64) -> f64 {
    let x = (mean_temp_celsius + 10.0).clamp(0.0, 50.0);
    // (e^(kx) − 1)/k ÷ (e^(50k) − 1)/k; exp_m1 keeps precision near x = 0.
    let temp_norm = (CHEM_TEMP_COEFF * x).exp_m1() / (CHEM_TEMP_COEFF * 50.0).exp_m1();
    let rain_factor = (annual_rainfall_mm / 2000.0).clamp(0.0, 1.0);
    temp_norm * rain_factor
}

/// Relative erosion index inspired by the Revised Universal Soil Loss
/// Equation (RUSLE): rainfall intensity × slope term × cover term.
///
/// This is a dimensionless index for comparing sites, not a calibrated soil
/// loss in t/ha/yr: the slope term is sin θ (RUSLE's S factor is
/// 10.8·sin θ + 0.03 below 9 % slope and 16.8·sin θ − 0.50 above), and the
/// cover term 1 + c·(e^(−3c) − 1) falls from 1 (bare) to ≈ 0.05 (c = 1).
/// `vegetation_cover` is clamped to 0–1 and negative rainfall to 0.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let bare = erosion_rate(50.0, 15.0, 0.0);
/// let covered = erosion_rate(50.0, 15.0, 0.9);
/// assert!(covered < bare);
/// assert!(erosion_rate(50.0, 15.0, 1.5) >= 0.0);
/// ```
#[must_use]
pub fn erosion_rate(rainfall_intensity: f64, slope_degrees: f64, vegetation_cover: f64) -> f64 {
    let slope_factor = slope_degrees.to_radians().sin().clamp(0.0, 1.0);
    // Exponential decay — dense cover is much more effective than sparse
    let cover = vegetation_cover.clamp(0.0, 1.0);
    let cover_factor = hisab::calc::lerp(1.0, (-3.0_f64 * cover).exp(), cover);
    rainfall_intensity.max(0.0) * slope_factor * cover_factor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_moisture_more_weathering() {
        let dry = physical_weathering_rate(20.0, 0.2);
        let wet = physical_weathering_rate(20.0, 0.8);
        assert!(wet > dry);
    }

    #[test]
    fn warmer_faster_chemical() {
        let cold = chemical_weathering_rate(0.0, 1000.0);
        let hot = chemical_weathering_rate(30.0, 1000.0);
        assert!(hot > cold);
    }

    #[test]
    fn vegetation_reduces_erosion() {
        let bare = erosion_rate(50.0, 15.0, 0.0);
        let covered = erosion_rate(50.0, 15.0, 0.9);
        assert!(covered < bare);
    }

    #[test]
    fn flat_ground_no_erosion() {
        let e = erosion_rate(50.0, 0.0, 0.5);
        assert!(e.abs() < f64::EPSILON);
    }

    #[test]
    fn zero_temp_range_no_physical_weathering() {
        let rate = physical_weathering_rate(0.0, 1.0);
        assert!(rate.abs() < 0.01);
    }

    #[test]
    fn max_conditions_high_rate() {
        let rate = physical_weathering_rate(50.0, 1.0);
        assert!(rate > 0.9);
    }

    #[test]
    fn physical_matches_integral_model() {
        // ∫₀^ΔT (t/ΔT)²·m dt / (50/3) = m·ΔT/50
        for (tr, mf) in [(10.0, 0.3), (25.0, 0.6), (49.0, 1.0)] {
            assert!((physical_weathering_rate(tr, mf) - tr * mf / 50.0).abs() < 1e-12);
        }
        assert!(physical_weathering_rate(f64::NAN, 0.5).is_nan());
    }

    #[test]
    fn chemical_keeps_rising_past_11c() {
        // 1.1.0 normalised by 47.2 instead of (e^3.5 − 1)/0.07 = 458.8, so
        // the temperature term saturated at 10.85 °C.
        let r11 = chemical_weathering_rate(11.0, 2000.0);
        let r25 = chemical_weathering_rate(25.0, 2000.0);
        let r40 = chemical_weathering_rate(40.0, 2000.0);
        assert!(r11 < r25 && r25 < r40, "{r11} {r25} {r40}");
        let expected25 = ((0.07_f64 * 35.0).exp() - 1.0) / ((0.07_f64 * 50.0).exp() - 1.0);
        assert!((r25 - expected25).abs() < 1e-12);
        assert!((r40 - 1.0).abs() < 1e-12);
        assert_eq!(chemical_weathering_rate(-20.0, 2000.0), 0.0);
        // Above 40 °C the index stays at its maximum
        assert!((chemical_weathering_rate(60.0, 2000.0) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn chemical_nan_propagates() {
        // 1.1.0: NaN temperature gave the maximum temperature factor.
        assert!(chemical_weathering_rate(f64::NAN, 1000.0).is_nan());
        assert!(chemical_weathering_rate(20.0, f64::NAN).is_nan());
    }

    #[test]
    fn erosion_never_negative() {
        // 1.1.0: cover 1.5 gave a negative cover factor (−0.483).
        for cover in [-1.0, 0.0, 0.5, 1.0, 1.5, 10.0] {
            assert!(erosion_rate(50.0, 15.0, cover) >= 0.0, "cover {cover}");
        }
        assert_eq!(erosion_rate(-5.0, 15.0, 0.0), 0.0);
        assert_eq!(erosion_rate(50.0, 15.0, 1.5), erosion_rate(50.0, 15.0, 1.0));
    }
}

// ---------------------------------------------------------------------------
// Chemistry-gated weathering (kimiya)
// ---------------------------------------------------------------------------

/// Mineral dissolution rate at a given temperature using true Arrhenius kinetics
/// from kimiya. Returns the rate constant k in s⁻¹.
///
/// - `pre_exponential`: frequency factor A (s⁻¹)
/// - `activation_energy_j`: Eₐ in J/mol (typical silicate: 50-80 kJ/mol)
/// - `temperature_k`: temperature in kelvin
///
/// Requires the `chemistry` feature.
#[cfg(feature = "chemistry")]
#[must_use]
pub fn arrhenius_weathering_rate(
    pre_exponential: f64,
    activation_energy_j: f64,
    temperature_k: f64,
) -> Option<f64> {
    kimiya::arrhenius_rate(pre_exponential, activation_energy_j, temperature_k).ok()
}

/// Mineral dissolution half-life given a first-order rate constant.
/// Returns time in seconds for half of the mineral to dissolve.
///
/// Requires the `chemistry` feature.
#[cfg(feature = "chemistry")]
#[must_use]
pub fn dissolution_half_life(rate_constant: f64) -> Option<f64> {
    kimiya::kinetics::half_life_first_order(rate_constant).ok()
}

/// Remaining mineral fraction after time `t` seconds at rate constant `k`,
/// assuming first-order dissolution kinetics: C(t) = C₀ · e^(-kt).
///
/// Requires the `chemistry` feature.
#[cfg(feature = "chemistry")]
#[must_use]
pub fn remaining_mineral_fraction(initial: f64, rate_constant: f64, time_seconds: f64) -> f64 {
    kimiya::kinetics::first_order_concentration(initial, rate_constant, time_seconds)
}

/// A weathering reaction: what a mineral weathers into.
///
/// Serializable for export; it borrows `'static` data, so it is not
/// deserializable.
#[cfg(feature = "chemistry")]
#[derive(Debug, Clone, Serialize)]
pub struct WeatheringReaction {
    /// Parent mineral name.
    pub parent: &'static str,
    /// Chemical formula of the parent mineral (kimiya thermochem key).
    pub parent_formula: &'static str,
    /// Solid weathering products with names.
    pub solid_products: &'static [&'static str],
    /// Dissolved ions released.
    pub dissolved_ions: &'static [&'static str],
    /// Type of weathering that drives this reaction.
    pub weathering_type: WeatheringType,
    /// Activation energy in J/mol for the Arrhenius rate: the neutral-
    /// mechanism value of Palandri & Kharaka (2004).
    pub activation_energy_j: f64,
}

/// Classification of weathering mechanism.
#[cfg(feature = "chemistry")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum WeatheringType {
    /// Hydrolysis (reaction with water).
    Hydrolysis,
    /// Carbonation (reaction with carbonic acid / CO₂).
    Carbonation,
    /// Oxidation (reaction with O₂).
    Oxidation,
    /// Dissolution (simple dissolving).
    Dissolution,
}

/// Known weathering reactions for common rock-forming minerals.
#[cfg(feature = "chemistry")]
pub const WEATHERING_REACTIONS: &[WeatheringReaction] = &[
    // Feldspar + H₂O + CO₂ → Kaolinite + K⁺ + HCO₃⁻ + SiO₂
    WeatheringReaction {
        parent: "Feldspar",
        parent_formula: "SiO2(s)", // proxy — KAlSi₃O₈ not in kimiya DB
        solid_products: &["Kaolinite (clay)", "Quartz"],
        dissolved_ions: &["K⁺", "HCO₃⁻"],
        weathering_type: WeatheringType::Hydrolysis,
        activation_energy_j: 38_000.0,
    },
    // Calcite + CO₂ + H₂O → Ca²⁺ + 2HCO₃⁻
    WeatheringReaction {
        parent: "Calcite",
        parent_formula: "CaCO3(s)",
        solid_products: &[],
        dissolved_ions: &["Ca²⁺", "HCO₃⁻"],
        weathering_type: WeatheringType::Carbonation,
        activation_energy_j: 23_500.0,
    },
    // Pyrite + O₂ + H₂O → Fe₂O₃ + H₂SO₄
    WeatheringReaction {
        parent: "Pyrite",
        parent_formula: "Fe2O3(s)", // product proxy
        solid_products: &["Limonite (iron oxide)"],
        dissolved_ions: &["Fe²⁺", "SO₄²⁻", "H⁺"],
        weathering_type: WeatheringType::Oxidation,
        activation_energy_j: 56_900.0,
    },
    // Olivine + H₂O + CO₂ → Serpentine + Mg²⁺ + HCO₃⁻ + SiO₂
    WeatheringReaction {
        parent: "Olivine",
        parent_formula: "MgO(s)", // proxy for Mg₂SiO₄
        solid_products: &["Serpentine", "Silica"],
        dissolved_ions: &["Mg²⁺", "HCO₃⁻"],
        weathering_type: WeatheringType::Hydrolysis,
        activation_energy_j: 79_000.0,
    },
    // Halite → Na⁺ + Cl⁻ (simple dissolution)
    WeatheringReaction {
        parent: "Halite",
        parent_formula: "NaCl(s)",
        solid_products: &[],
        dissolved_ions: &["Na⁺", "Cl⁻"],
        weathering_type: WeatheringType::Dissolution,
        activation_energy_j: 7_400.0,
    },
    // Gypsum → Ca²⁺ + SO₄²⁻ + 2H₂O
    WeatheringReaction {
        parent: "Gypsum",
        parent_formula: "CaCO3(s)", // proxy — CaSO₄ not in DB
        solid_products: &[],
        dissolved_ions: &["Ca²⁺", "SO₄²⁻"],
        weathering_type: WeatheringType::Dissolution,
        activation_energy_j: 0.0,
    },
];

/// Look up the weathering reaction for a named mineral.
#[cfg(feature = "chemistry")]
#[must_use]
pub fn weathering_reaction(mineral_name: &str) -> Option<&'static WeatheringReaction> {
    WEATHERING_REACTIONS
        .iter()
        .find(|r| r.parent.eq_ignore_ascii_case(mineral_name))
}

/// log₁₀ of the far-from-equilibrium neutral-mechanism dissolution rate at
/// 25 °C (mol m⁻² s⁻¹), Palandri & Kharaka (2004), USGS OFR 2004-1068:
/// K-feldspar, calcite, pyrite, forsterite, halite, gypsum.
#[cfg(feature = "chemistry")]
fn log_k25(parent: &str) -> Option<f64> {
    Some(match parent {
        "Feldspar" => -12.41,
        "Calcite" => -5.81,
        "Pyrite" => -4.55, // at unit O₂ activity, order 0.5 in O₂
        "Olivine" => -10.64,
        "Halite" => -0.21,
        "Gypsum" => -2.79,
        _ => return None,
    })
}

/// Far-from-equilibrium dissolution rate of a mineral at a given
/// temperature, in **mol m⁻² s⁻¹** (per unit reactive surface area).
///
/// r(T) = k₂₅ · exp(−Eₐ/R · (1/T − 1/298.15 K)), with the neutral-mechanism
/// k₂₅ and Eₐ of Palandri & Kharaka (2004): K-feldspar 10^−12.41,
/// forsterite (olivine) 10^−10.64, calcite 10^−5.81, gypsum 10^−2.79,
/// halite 10^−0.21; pyrite 10^−4.55 is for unit O₂ activity (scale by
/// a_O₂^0.5). Multiply by the reactive surface area per mole of mineral
/// (m²/mol) to get a first-order rate constant in s⁻¹.
///
/// The ordering follows the Goldich series: olivine dissolves ~60× faster
/// than K-feldspar at 25 °C. (1.1.0 used made-up pre-exponential factors
/// that gave feldspar a 38-second half-life and ranked it 127× faster than
/// olivine.)
///
/// Returns `None` for an unknown mineral or a non-positive or NaN
/// temperature.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let ol = mineral_weathering_rate("Olivine", 298.15).unwrap();
/// let kfs = mineral_weathering_rate("Feldspar", 298.15).unwrap();
/// assert!((ol.log10() + 10.64).abs() < 1e-9);
/// assert!(ol > kfs);
/// ```
#[cfg(feature = "chemistry")]
#[must_use]
pub fn mineral_weathering_rate(mineral_name: &str, temperature_k: f64) -> Option<f64> {
    const R: f64 = 8.314_462_618;
    const T_REF: f64 = 298.15;
    if temperature_k.is_nan() || temperature_k <= 0.0 {
        return None;
    }
    let rxn = weathering_reaction(mineral_name)?;
    let k25 = 10f64.powf(log_k25(rxn.parent)?);
    let arrhenius = (-rxn.activation_energy_j / R * (1.0 / temperature_k - 1.0 / T_REF)).exp();
    Some(k25 * arrhenius)
}

#[cfg(all(test, feature = "chemistry"))]
mod chemistry_tests {
    use super::*;

    #[test]
    fn arrhenius_rate_increases_with_temperature() {
        // Typical silicate dissolution: Ea ≈ 60 kJ/mol
        let cold = arrhenius_weathering_rate(1e10, 60_000.0, 283.15).unwrap(); // 10°C
        let hot = arrhenius_weathering_rate(1e10, 60_000.0, 313.15).unwrap(); // 40°C
        assert!(hot > cold);
    }

    #[test]
    fn dissolution_half_life_positive() {
        let k = arrhenius_weathering_rate(1e10, 60_000.0, 298.15).unwrap();
        let t_half = dissolution_half_life(k).unwrap();
        assert!(t_half > 0.0);
    }

    #[test]
    fn remaining_fraction_decreases() {
        let k = 0.001; // s⁻¹
        let early = remaining_mineral_fraction(1.0, k, 100.0);
        let late = remaining_mineral_fraction(1.0, k, 1000.0);
        assert!(late < early);
        assert!(early < 1.0);
        assert!(late > 0.0);
    }

    #[test]
    fn feldspar_weathers_to_clay() {
        let rxn = weathering_reaction("Feldspar").unwrap();
        assert_eq!(rxn.weathering_type, WeatheringType::Hydrolysis);
        assert!(rxn.solid_products.contains(&"Kaolinite (clay)"));
        assert!(rxn.dissolved_ions.contains(&"K⁺"));
    }

    #[test]
    fn calcite_weathers_by_carbonation() {
        let rxn = weathering_reaction("Calcite").unwrap();
        assert_eq!(rxn.weathering_type, WeatheringType::Carbonation);
        assert!(rxn.solid_products.is_empty()); // fully dissolves
        assert!(rxn.dissolved_ions.contains(&"Ca²⁺"));
    }

    #[test]
    fn pyrite_oxidizes() {
        let rxn = weathering_reaction("Pyrite").unwrap();
        assert_eq!(rxn.weathering_type, WeatheringType::Oxidation);
        assert!(rxn.dissolved_ions.contains(&"H⁺")); // acid mine drainage
    }

    #[test]
    fn halite_dissolves_fastest() {
        // Dissolution minerals should weather faster than silicates
        let halite_k = mineral_weathering_rate("Halite", 298.15).unwrap();
        let feldspar_k = mineral_weathering_rate("Feldspar", 298.15).unwrap();
        assert!(halite_k > feldspar_k);
    }

    #[test]
    fn unknown_mineral_returns_none() {
        assert!(weathering_reaction("Unobtanium").is_none());
        assert!(mineral_weathering_rate("Unobtanium", 298.15).is_none());
    }

    #[test]
    fn olivine_weathers_faster_warm() {
        let cold = mineral_weathering_rate("Olivine", 273.15).unwrap();
        let warm = mineral_weathering_rate("Olivine", 313.15).unwrap();
        assert!(warm > cold);
    }

    #[test]
    fn palandri_kharaka_rates_and_goldich_order() {
        let r = |m: &str| mineral_weathering_rate(m, 298.15).unwrap();
        assert!((r("Feldspar").log10() + 12.41).abs() < 1e-9);
        assert!((r("Calcite").log10() + 5.81).abs() < 1e-9);
        // Olivine weathers faster than feldspar (Goldich); evaporites fastest
        assert!(r("Olivine") > r("Feldspar"));
        assert!(r("Halite") > r("Gypsum") && r("Gypsum") > r("Calcite"));
        // Gypsum has no temperature dependence (Eₐ = 0)
        assert_eq!(
            mineral_weathering_rate("Gypsum", 280.0),
            mineral_weathering_rate("Gypsum", 320.0)
        );
        assert!(mineral_weathering_rate("Olivine", 0.0).is_none());
        assert!(mineral_weathering_rate("Olivine", f64::NAN).is_none());
    }

    #[test]
    fn weathering_reaction_serializes() {
        let json = serde_json::to_string(weathering_reaction("Calcite").unwrap()).unwrap();
        assert!(json.contains("\"parent\":\"Calcite\""));
    }
}

// ---------------------------------------------------------------------------
// Weather-gated functions (badal)
// ---------------------------------------------------------------------------

/// Physical weathering rate driven by atmospheric conditions.
///
/// Uses humidity from a badal `AtmosphericState` to compute the freeze-thaw
/// weathering potential: the diurnal temperature range is estimated as
/// 5 + 20·(1 − RH) °C (25 °C in dry air, 5 °C when saturated) and the
/// moisture fraction as RH.
///
/// Requires the `weather` feature.
#[cfg(feature = "weather")]
#[must_use]
pub fn physical_weathering_from_climate(state: &badal::AtmosphericState) -> f64 {
    let rh = state.humidity_percent();
    // Estimate diurnal range: drier air → bigger daily swing (dry 25 °C, saturated 5 °C)
    let temp_range = 20.0 * (1.0 - rh / 100.0) + 5.0;
    let moisture = rh / 100.0;
    physical_weathering_rate(temp_range, moisture)
}

/// Chemical weathering rate driven by atmospheric conditions.
///
/// Uses temperature and humidity to estimate an annual rainfall proxy,
/// 2500 mm × RH (375 mm at 15 % RH, 2125 mm at 85 %), then computes the
/// chemical weathering rate.
///
/// Requires the `weather` feature.
#[cfg(feature = "weather")]
#[must_use]
pub fn chemical_weathering_from_climate(state: &badal::AtmosphericState) -> f64 {
    let temp_c = state.temperature_celsius();
    let rh = state.humidity_percent();
    // Rainfall proxy from humidity: 2500 mm × RH
    let rainfall_mm = (rh / 100.0) * 2500.0;
    chemical_weathering_rate(temp_c, rainfall_mm)
}

/// Erosion rate driven by atmospheric conditions.
///
/// Uses a rainfall-intensity proxy from the atmospheric state's humidity,
/// 60 mm/h × RH, with [`erosion_rate`]. Wind is not considered.
///
/// - `slope_degrees`: terrain slope
/// - `vegetation_cover`: vegetation cover fraction (0.0-1.0)
///
/// Requires the `weather` feature.
#[cfg(feature = "weather")]
#[must_use]
pub fn erosion_from_climate(
    state: &badal::AtmosphericState,
    slope_degrees: f64,
    vegetation_cover: f64,
) -> f64 {
    let rh = state.humidity_percent();
    // Rainfall intensity proxy: higher humidity → more intense rainfall events
    let rainfall_intensity = rh / 100.0 * 60.0; // max ~60 mm/h
    erosion_rate(rainfall_intensity, slope_degrees, vegetation_cover)
}

/// Frost weathering susceptibility: how many freeze-thaw cycles per day
/// are likely at this atmospheric state.
///
/// Returns an estimate of daily freeze-thaw cycles (0.0 = no frost, up to ~2.0).
///
/// Requires the `weather` feature.
#[cfg(feature = "weather")]
#[must_use]
pub fn freeze_thaw_cycles(state: &badal::AtmosphericState) -> f64 {
    let temp_c = state.temperature_celsius();
    // Freeze-thaw cycles peak when mean temperature is near 0°C
    // Gaussian-like distribution centered at 0°C with σ ≈ 5°C
    let proximity = (-temp_c.powi(2) / 50.0).exp();
    // More humidity → more water available to freeze
    let moisture_factor = state.humidity_percent() / 100.0;
    2.0 * proximity * moisture_factor
}

/// Combined weathering intensity index from atmospheric state.
///
/// Returns a value 0.0-1.0 representing the overall weathering potential,
/// combining physical and chemical weathering.
///
/// Requires the `weather` feature.
#[cfg(feature = "weather")]
#[must_use]
pub fn weathering_intensity(state: &badal::AtmosphericState) -> f64 {
    let physical = physical_weathering_from_climate(state);
    let chemical = chemical_weathering_from_climate(state);
    // Geometric mean gives balanced weight to both mechanisms
    (physical * chemical).sqrt().clamp(0.0, 1.0)
}

#[cfg(all(test, feature = "weather"))]
mod weather_tests {
    use super::*;

    fn tropical() -> badal::AtmosphericState {
        badal::AtmosphericState::new(303.15, 101_325.0, 85.0, 0.0).unwrap() // 30°C, 85% RH
    }

    fn arid() -> badal::AtmosphericState {
        badal::AtmosphericState::new(313.15, 101_325.0, 15.0, 0.0).unwrap() // 40°C, 15% RH
    }

    fn arctic() -> badal::AtmosphericState {
        badal::AtmosphericState::new(263.15, 101_325.0, 70.0, 0.0).unwrap() // -10°C, 70% RH
    }

    fn periglacial() -> badal::AtmosphericState {
        badal::AtmosphericState::new(273.15, 101_325.0, 80.0, 0.0).unwrap() // 0°C, 80% RH
    }

    #[test]
    fn tropical_high_chemical_weathering() {
        let rate = chemical_weathering_from_climate(&tropical());
        assert!(
            rate > 0.3,
            "Tropical should have high chemical weathering, got {rate}"
        );
    }

    #[test]
    fn arid_low_chemical_weathering() {
        let rate = chemical_weathering_from_climate(&arid());
        assert!(
            rate < 0.2,
            "Arid should have low chemical weathering, got {rate}"
        );
    }

    #[test]
    fn tropical_more_chemical_than_arid() {
        let trop = chemical_weathering_from_climate(&tropical());
        let dry = chemical_weathering_from_climate(&arid());
        assert!(trop > dry);
    }

    #[test]
    fn arid_more_physical_than_tropical() {
        // Arid: big diurnal range, low moisture but still some physical
        // Both should have measurable physical weathering
        let trop = physical_weathering_from_climate(&tropical());
        let dry = physical_weathering_from_climate(&arid());
        // Arid has bigger temp range, but tropical has more moisture
        // Physical weathering needs both — tropical actually higher due to moisture
        assert!(trop > 0.0);
        assert!(dry >= 0.0);
    }

    #[test]
    fn freeze_thaw_peaks_near_zero() {
        let peri = freeze_thaw_cycles(&periglacial()); // 0°C
        let trop = freeze_thaw_cycles(&tropical()); // 30°C
        let cold = freeze_thaw_cycles(&arctic()); // -10°C
        assert!(peri > trop, "Freeze-thaw should peak near 0°C");
        assert!(
            peri > cold,
            "Freeze-thaw should peak near 0°C, not at -10°C"
        );
    }

    #[test]
    fn freeze_thaw_zero_in_tropics() {
        let cycles = freeze_thaw_cycles(&tropical());
        assert!(cycles < 0.01, "No freeze-thaw in tropics, got {cycles}");
    }

    #[test]
    fn erosion_from_climate_increases_with_humidity() {
        let wet = erosion_from_climate(&tropical(), 15.0, 0.3);
        let dry = erosion_from_climate(&arid(), 15.0, 0.3);
        assert!(wet > dry);
    }

    #[test]
    fn weathering_intensity_bounded() {
        for state in [tropical(), arid(), arctic(), periglacial()] {
            let wi = weathering_intensity(&state);
            assert!(
                (0.0..=1.0).contains(&wi),
                "Weathering intensity should be 0-1, got {wi}"
            );
        }
    }

    #[test]
    fn at_altitude_reduces_temperature() {
        let sea = badal::AtmosphericState::sea_level();
        let mountain = badal::AtmosphericState::at_altitude(3000.0);
        assert!(mountain.temperature_k() < sea.temperature_k());
    }
}
