//! Geothermal modeling — heat flow, thermal gradients, and metamorphic phase
//! transitions powered by the ushma thermodynamics crate.
//!
//! Requires the `thermodynamics` feature.

use serde::{Deserialize, Serialize};
use ushma::state;
use ushma::transfer;

/// Geothermal heat flow through an area via Fourier's law of conduction.
///
/// - `conductivity`: thermal conductivity of rock in W/(m·K)
/// - `area`: cross-sectional area in m²
/// - `t_deep`: deep temperature in K
/// - `t_surface`: surface temperature in K
/// - `depth`: depth in metres
///
/// Returns the heat flow in watts (k·A·ΔT/Δz; divide by `area` for the heat
/// flux density in W/m²), or `None` for inputs ushma rejects (non-finite,
/// negative conductivity or area, non-positive depth).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let q = heat_flux(2.5, 1.0, 373.15, 288.15, 1000.0);
/// assert!(q.unwrap() > 0.0);
/// ```
#[must_use]
pub fn heat_flux(
    conductivity: f64,
    area: f64,
    t_deep: f64,
    t_surface: f64,
    depth: f64,
) -> Option<f64> {
    transfer::conduction(conductivity, area, t_deep, t_surface, depth).ok()
}

/// Temperature at depth given a surface temperature and geothermal gradient.
///
/// - `surface_temp_k`: surface temperature in kelvin
/// - `gradient_k_per_m`: geothermal gradient (typical: ~0.025 K/m = 25°C/km)
/// - `depth_m`: depth in metres
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let t = temperature_at_depth(288.15, 0.025, 1000.0);
/// assert!((t - 313.15).abs() < 0.01);
/// ```
#[must_use]
pub fn temperature_at_depth(surface_temp_k: f64, gradient_k_per_m: f64, depth_m: f64) -> f64 {
    surface_temp_k + gradient_k_per_m * depth_m
}

/// Thermal diffusivity of a rock given its thermal properties.
///
/// - `conductivity`: W/(m·K)
/// - `density`: kg/m³
/// - `specific_heat`: J/(kg·K)
///
/// Returns diffusivity in m²/s.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let alpha = rock_thermal_diffusivity(2.5, 2700.0, 790.0).unwrap();
/// assert!(alpha > 1e-7 && alpha < 1e-5);
/// ```
#[must_use]
pub fn rock_thermal_diffusivity(
    conductivity: f64,
    density: f64,
    specific_heat: f64,
) -> Option<f64> {
    transfer::thermal_diffusivity(conductivity, density, specific_heat).ok()
}

/// Heat stored in a rock body (Q = mcΔT).
///
/// - `mass_kg`: mass of rock body in kg
/// - `specific_heat`: J/(kg·K)
/// - `delta_t`: temperature change in K
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let q = heat_stored(1.0, 790.0, 100.0);
/// assert!((q - 79_000.0).abs() < 1.0);
/// ```
#[must_use]
pub fn heat_stored(mass_kg: f64, specific_heat: f64, delta_t: f64) -> f64 {
    transfer::heat_stored(mass_kg, specific_heat, delta_t)
}

/// Pressure at depth in the lithosphere (lithostatic pressure).
///
/// - `density`: average rock density in kg/m³
/// - `gravity`: gravitational acceleration (9.81 m/s²)
/// - `depth_m`: depth in metres
///
/// Returns pressure in pascals.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let p = lithostatic_pressure(2700.0, 9.81, 1000.0);
/// assert!((p - 26_487_000.0).abs() < 1000.0);
/// ```
#[must_use]
pub fn lithostatic_pressure(density: f64, gravity: f64, depth_m: f64) -> f64 {
    density * gravity * depth_m
}

/// Gibbs free energy to assess metamorphic reaction feasibility.
/// G = H - TS; negative ΔG means the reaction is spontaneous.
///
/// - `enthalpy`: H in joules
/// - `temperature`: T in kelvin
/// - `entropy`: S in J/K
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let g = gibbs_energy(-50_000.0, 298.15, 100.0);
/// assert!(g < 0.0);
/// ```
#[must_use]
pub fn gibbs_energy(enthalpy: f64, temperature: f64, entropy: f64) -> f64 {
    ushma::entropy::gibbs(enthalpy, temperature, entropy)
}

/// Check if a metamorphic reaction is thermodynamically spontaneous.
/// Returns `true` when ΔG < 0.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert!(is_spontaneous(-50_000.0, 298.15, 100.0));
/// assert!(!is_spontaneous(50_000.0, 298.15, 10.0));
/// ```
#[must_use]
pub fn is_spontaneous(delta_h: f64, temperature: f64, delta_s: f64) -> bool {
    gibbs_energy(delta_h, temperature, delta_s) < 0.0
}

/// Pressure of a volatile phase (e.g., CO₂, H₂O) at depth using the ideal gas
/// law from ushma.
///
/// - `moles`: amount of volatile in mol
/// - `temperature_k`: temperature in kelvin
/// - `volume_m3`: available pore volume in m³
///
/// Returns pressure in pascals.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let p = volatile_pressure(1.0, 473.15, 0.001).unwrap();
/// assert!(p > 3_000_000.0 && p < 5_000_000.0);
/// ```
#[must_use]
pub fn volatile_pressure(moles: f64, temperature_k: f64, volume_m3: f64) -> Option<f64> {
    state::ideal_gas_pressure(moles, temperature_k, volume_m3).ok()
}

/// Metamorphic facies classification based on pressure-temperature conditions.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let facies = classify_facies(350.0, 0.4);
/// assert_eq!(facies, MetamorphicFacies::Greenschist);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MetamorphicFacies {
    /// Very low grade: T ≤ 200 °C at P ≤ 0.6 GPa (diagenesis to zeolite
    /// facies).
    Zeolite,
    /// 200 < T ≤ 450 °C at P ≤ 0.6 GPa. Chlorite, epidote stable.
    Greenschist,
    /// 450 < T ≤ 500 °C at P ≤ 0.6 GPa, and 500 < T ≤ 700 °C at
    /// 0.3–1.2 GPa. Amphibole, garnet.
    Amphibolite,
    /// T > 700 °C, 0.3–1.2 GPa. Pyroxene, sillimanite.
    Granulite,
    /// High P, low T: P > 0.6 GPa and T < 500 °C (outside the eclogite
    /// field). Glaucophane, lawsonite.
    Blueschist,
    /// P > 1.2 GPa and T > 450 °C. Omphacite, garnet.
    Eclogite,
    /// Contact metamorphism: T > 500 °C and P < 0.3 GPa. Hornfels.
    ContactHornfels,
}

/// Classify metamorphic facies from temperature and pressure.
///
/// A simplified partition of P–T space with straight-line boundaries,
/// tested in the order eclogite, blueschist, contact hornfels, then by
/// temperature: granulite above 700 °C, amphibolite above 450 °C,
/// greenschist above 200 °C, else zeolite. Real facies boundaries are
/// curved reaction zones (e.g. Spear 1993), so expect disagreement near the
/// edges: for instance 800 °C at 1.3 GPa is high-pressure granulite in most
/// grids but `Eclogite` here.
///
/// - `temperature_c`: temperature in degrees Celsius
/// - `pressure_gpa`: pressure in gigapascals
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(classify_facies(150.0, 0.1), MetamorphicFacies::Zeolite);
/// assert_eq!(classify_facies(600.0, 1.5), MetamorphicFacies::Eclogite);
/// ```
#[must_use]
pub fn classify_facies(temperature_c: f64, pressure_gpa: f64) -> MetamorphicFacies {
    // Eclogite: high P, moderate-high T
    if pressure_gpa > 1.2 && temperature_c > 450.0 {
        MetamorphicFacies::Eclogite
    }
    // Blueschist: high P, low T
    else if pressure_gpa > 0.6 && temperature_c < 500.0 {
        MetamorphicFacies::Blueschist
    }
    // Contact hornfels: high T, low P
    else if temperature_c > 500.0 && pressure_gpa < 0.3 {
        MetamorphicFacies::ContactHornfels
    }
    // Granulite: high T
    else if temperature_c > 700.0 {
        MetamorphicFacies::Granulite
    }
    // Amphibolite: moderate-high T
    else if temperature_c > 450.0 {
        MetamorphicFacies::Amphibolite
    }
    // Greenschist: moderate T
    else if temperature_c > 200.0 {
        MetamorphicFacies::Greenschist
    }
    // Zeolite: low T
    else {
        MetamorphicFacies::Zeolite
    }
}

/// Classify metamorphic facies at a given depth using typical crustal values.
///
/// - `depth_km`: depth in kilometres
/// - `gradient_c_per_km`: geothermal gradient in °C/km (typical: 25)
/// - `surface_temp_c`: surface temperature in °C
/// - `rock_density`: average rock density in kg/m³ (typical: 2700)
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let f = facies_at_depth(5.0, 25.0, 15.0, 2700.0);
/// assert_eq!(f, MetamorphicFacies::Zeolite);
/// ```
#[must_use]
pub fn facies_at_depth(
    depth_km: f64,
    gradient_c_per_km: f64,
    surface_temp_c: f64,
    rock_density: f64,
) -> MetamorphicFacies {
    let temp_c = surface_temp_c + gradient_c_per_km * depth_km;
    let pressure_pa = lithostatic_pressure(rock_density, 9.81, depth_km * 1000.0);
    let pressure_gpa = pressure_pa / 1e9;
    classify_facies(temp_c, pressure_gpa)
}

/// Error function, Abramowitz & Stegun (1964) 7.1.26: |error| < 1.5 × 10⁻⁷.
fn erf(x: f64) -> f64 {
    const P: f64 = 0.327_591_1;
    const A: [f64; 5] = [
        0.254_829_592,
        -0.284_496_736,
        1.421_413_741,
        -1.453_152_027,
        1.061_405_429,
    ];
    let ax = x.abs();
    if ax < 1e-3 {
        // Maclaurin series: A&S 7.1.26's absolute error (~1e-9 at 0) would
        // dominate here.
        return std::f64::consts::FRAC_2_SQRT_PI * x * (1.0 - x * x / 3.0);
    }
    let t = 1.0 / (1.0 + P * ax);
    let poly = t * (A[0] + t * (A[1] + t * (A[2] + t * (A[3] + t * A[4]))));
    let y = 1.0 - poly * (-ax * ax).exp();
    y.copysign(x)
}

/// Inverse of [`erf`] on (0, 1) by Newton iteration from Winitzki's
/// approximation.
fn erf_inv(y: f64) -> f64 {
    const A: f64 = 0.147;
    if y.abs() < 1e-6 {
        // erf(x) ≈ 2x/√π; relative error ~y²
        return y / std::f64::consts::FRAC_2_SQRT_PI;
    }
    let ln = (1.0 - y * y).ln();
    let b = 2.0 / (std::f64::consts::PI * A) + ln / 2.0;
    let mut x = ((b * b - ln / A).sqrt() - b).sqrt().copysign(y);
    // Newton converges quadratically from Winitzki's ~1e-3 start: two or
    // three steps reach machine precision.
    for _ in 0..4 {
        let fx = erf(x) - y;
        let dfx = std::f64::consts::FRAC_2_SQRT_PI * (-x * x).exp();
        if dfx == 0.0 {
            break;
        }
        let step = fx / dfx;
        x -= step;
        if step.abs() <= 1e-15 * x.abs() {
            break;
        }
    }
    x
}

/// Temperature of a cooling magma intrusion at its centre after time `t`.
///
/// Jaeger's (1964) conductive cooling of a sheet (dike or sill) of
/// half-width a emplaced instantaneously in country rock of the same
/// diffusivity κ, without latent heat:
///
/// T(t) = T_country + (T_magma − T_country) · erf(a / (2√(κt)))
///
/// - `magma_temp_k`: initial magma temperature in kelvin (e.g., 1473 K for basalt)
/// - `country_temp_k`: country rock temperature in kelvin
/// - `half_width_m`: half-thickness of the intrusion in metres
/// - `diffusivity_m2_s`: thermal diffusivity of the intrusion in m²/s
/// - `time_seconds`: elapsed time since emplacement
///
/// Returns temperature in kelvin at the centre of the intrusion
/// (`magma_temp_k` for t ≤ 0, NaN for non-positive half-width or
/// diffusivity). A 100 m sheet (a = 50 m, κ = 10⁻⁶ m²/s) loses half its
/// excess temperature in about 87 years.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let t = intrusion_cooling(1473.0, 573.0, 50.0, 1e-6, 0.0);
/// assert!((t - 1473.0).abs() < 0.01);
/// let yr = 365.25 * 86400.0;
/// let t87 = intrusion_cooling(1473.0, 573.0, 50.0, 1e-6, 87.0 * yr);
/// assert!((t87 - 1023.0).abs() < 2.0); // halfway to country temperature
/// ```
#[must_use]
pub fn intrusion_cooling(
    magma_temp_k: f64,
    country_temp_k: f64,
    half_width_m: f64,
    diffusivity_m2_s: f64,
    time_seconds: f64,
) -> f64 {
    if !(half_width_m > 0.0 && diffusivity_m2_s > 0.0) {
        return f64::NAN;
    }
    if time_seconds <= 0.0 {
        return magma_temp_k;
    }
    let fraction = erf(half_width_m / (2.0 * (diffusivity_m2_s * time_seconds).sqrt()));
    country_temp_k + (magma_temp_k - country_temp_k) * fraction
}

/// Time for a magma intrusion to cool to a target temperature at its centre.
///
/// Inverts [`intrusion_cooling`]: t = a² / (4κ · erf⁻¹(θ)²) with
/// θ = (T_target − T_country)/(T_magma − T_country).
///
/// Returns time in seconds, or `None` if the target is not strictly between
/// the country and magma temperatures, or the half-width or diffusivity is
/// not positive (or any input is NaN).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let time = intrusion_cooling_time(1473.0, 573.0, 800.0, 50.0, 1e-6);
/// assert!(time.unwrap() > 0.0);
/// ```
#[must_use]
pub fn intrusion_cooling_time(
    magma_temp_k: f64,
    country_temp_k: f64,
    target_temp_k: f64,
    half_width_m: f64,
    diffusivity_m2_s: f64,
) -> Option<f64> {
    if !(target_temp_k > country_temp_k && target_temp_k < magma_temp_k) {
        return None;
    }
    if !(half_width_m > 0.0 && diffusivity_m2_s > 0.0) {
        return None;
    }
    let theta = (target_temp_k - country_temp_k) / (magma_temp_k - country_temp_k);
    let x = erf_inv(theta);
    let t = half_width_m * half_width_m / (4.0 * diffusivity_m2_s * x * x);
    t.is_finite().then_some(t)
}

/// Peak temperature reached in the contact aureole at a distance from an
/// intrusion.
///
/// Jaeger's (1964) sheet solution, maximised over time. For a point at
/// distance d outside a sheet of half-width a the peak occurs when
/// 1/(2√κt) = u with u² = ln((2a + d)/d) / (4a(a + d)), giving
///
/// T_peak = T_country + ΔT/2 · [erf((2a + d)·u) − erf(d·u)]
///
/// which is independent of the diffusivity. The contact itself reaches
/// T_country + ΔT/2; points inside the intrusion (d < 0) return the magma
/// temperature, and a non-positive half-width returns the country
/// temperature.
///
/// - `distance_m`: distance from intrusion contact in metres
/// - `half_width_m`: half-thickness of the intrusion
/// - `magma_temp_k`: magma temperature at contact
/// - `country_temp_k`: far-field country rock temperature
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// // The contact peaks halfway between magma and country temperature
/// let t = contact_aureole_temperature(0.0, 50.0, 1473.0, 573.0);
/// assert!((t - 1023.0).abs() < 0.01);
/// // One half-width out: ~791 K
/// let t = contact_aureole_temperature(50.0, 50.0, 1473.0, 573.0);
/// assert!((t - 791.2).abs() < 0.5);
/// ```
#[must_use]
pub fn contact_aureole_temperature(
    distance_m: f64,
    half_width_m: f64,
    magma_temp_k: f64,
    country_temp_k: f64,
) -> f64 {
    let delta = magma_temp_k - country_temp_k;
    if distance_m.is_nan() || half_width_m.is_nan() {
        return f64::NAN;
    }
    if half_width_m <= 0.0 {
        return country_temp_k;
    }
    if distance_m < 0.0 {
        return magma_temp_k;
    }
    if distance_m == 0.0 {
        return country_temp_k + 0.5 * delta;
    }
    let (a, d) = (half_width_m, distance_m);
    let u = (((2.0 * a + d) / d).ln() / (4.0 * a * (a + d))).sqrt();
    country_temp_k + 0.5 * delta * (erf((2.0 * a + d) * u) - erf(d * u))
}

/// Thermal conductivities of common rock types in W/(m·K).
pub mod conductivity {
    pub const GRANITE: f64 = 2.5;
    pub const BASALT: f64 = 1.7;
    pub const SANDSTONE: f64 = 2.3;
    pub const LIMESTONE: f64 = 2.5;
    pub const MARBLE: f64 = 2.9;
    pub const SHALE: f64 = 1.5;
    pub const GNEISS: f64 = 2.7;
    pub const QUARTZITE: f64 = 5.0;
}

/// Specific heat capacities of common rock types in J/(kg·K).
pub mod specific_heat {
    pub const GRANITE: f64 = 790.0;
    pub const BASALT: f64 = 840.0;
    pub const SANDSTONE: f64 = 920.0;
    pub const LIMESTONE: f64 = 840.0;
    pub const MARBLE: f64 = 880.0;
    pub const SHALE: f64 = 760.0;
    pub const GNEISS: f64 = 800.0;
    pub const QUARTZITE: f64 = 740.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperature_increases_with_depth() {
        let surface = 288.15; // 15°C
        let gradient = 0.025; // 25°C/km
        let t_1km = temperature_at_depth(surface, gradient, 1000.0);
        let t_5km = temperature_at_depth(surface, gradient, 5000.0);
        assert!(t_1km > surface);
        assert!(t_5km > t_1km);
        assert!((t_1km - 313.15).abs() < 0.01); // 40°C at 1km
    }

    #[test]
    fn lithostatic_pressure_at_depth() {
        // ~26.5 MPa at 1km depth with granite density
        let p = lithostatic_pressure(2700.0, 9.81, 1000.0);
        assert!((p - 26_487_000.0).abs() < 1000.0);
    }

    #[test]
    fn heat_flux_positive_downward() {
        let q = heat_flux(conductivity::GRANITE, 1.0, 373.15, 288.15, 1000.0);
        assert!(q.is_some());
        assert!(q.unwrap() > 0.0);
    }

    #[test]
    fn granite_thermal_diffusivity() {
        let d = rock_thermal_diffusivity(conductivity::GRANITE, 2700.0, specific_heat::GRANITE);
        assert!(d.is_some());
        let alpha = d.unwrap();
        // Expected ~1.17e-6 m²/s
        assert!(alpha > 1e-7 && alpha < 1e-5);
    }

    #[test]
    fn heat_storage() {
        // 1 kg of granite heated 100K → ~79 kJ
        let q = heat_stored(1.0, specific_heat::GRANITE, 100.0);
        assert!((q - 79_000.0).abs() < 1000.0);
    }

    #[test]
    fn gibbs_spontaneity() {
        // Exothermic reaction with positive entropy change → always spontaneous
        assert!(is_spontaneous(-50_000.0, 298.15, 100.0));
        // Endothermic with small entropy gain at low temp → not spontaneous
        assert!(!is_spontaneous(50_000.0, 298.15, 10.0));
    }

    #[test]
    fn volatile_pressure_in_pore() {
        let p = volatile_pressure(1.0, 473.15, 0.001); // 1 mol CO₂, 200°C, 1 litre
        assert!(p.is_some());
        // PV=nRT → P ≈ 3.93 MPa
        let pa = p.unwrap();
        assert!(pa > 3_000_000.0 && pa < 5_000_000.0);
    }

    #[test]
    fn facies_zeolite_shallow() {
        assert_eq!(classify_facies(150.0, 0.1), MetamorphicFacies::Zeolite);
    }

    #[test]
    fn facies_greenschist() {
        assert_eq!(classify_facies(350.0, 0.4), MetamorphicFacies::Greenschist);
    }

    #[test]
    fn facies_amphibolite() {
        assert_eq!(classify_facies(550.0, 0.6), MetamorphicFacies::Amphibolite);
    }

    #[test]
    fn facies_granulite() {
        assert_eq!(classify_facies(800.0, 0.8), MetamorphicFacies::Granulite);
    }

    #[test]
    fn facies_blueschist_high_p_low_t() {
        assert_eq!(classify_facies(300.0, 1.0), MetamorphicFacies::Blueschist);
    }

    #[test]
    fn facies_eclogite_high_p_high_t() {
        assert_eq!(classify_facies(600.0, 1.5), MetamorphicFacies::Eclogite);
    }

    #[test]
    fn facies_contact_hornfels_high_t_low_p() {
        assert_eq!(
            classify_facies(600.0, 0.2),
            MetamorphicFacies::ContactHornfels
        );
    }

    #[test]
    fn facies_at_depth_shallow_is_zeolite() {
        // 5km, 25°C/km gradient, 15°C surface, granite
        let f = facies_at_depth(5.0, 25.0, 15.0, 2700.0);
        assert_eq!(f, MetamorphicFacies::Zeolite);
    }

    #[test]
    fn facies_at_depth_deep_is_higher_grade() {
        let shallow = facies_at_depth(5.0, 25.0, 15.0, 2700.0);
        let deep = facies_at_depth(20.0, 25.0, 15.0, 2700.0);
        // Deeper should be higher grade (not zeolite)
        assert_ne!(deep, shallow);
    }

    #[test]
    fn intrusion_starts_at_magma_temp() {
        let t = intrusion_cooling(1473.0, 573.0, 50.0, 1e-6, 0.0);
        assert!((t - 1473.0).abs() < 0.01);
    }

    #[test]
    fn intrusion_cools_over_time() {
        let early = intrusion_cooling(1473.0, 573.0, 50.0, 1e-6, 1_000_000.0);
        let late = intrusion_cooling(1473.0, 573.0, 50.0, 1e-6, 100_000_000.0);
        assert!(late < early);
        assert!(late >= 573.0); // never below country rock
    }

    #[test]
    fn intrusion_approaches_country_rock() {
        // After a very long time it approaches country rock temp; conductive
        // cooling decays only as a/√(πκt), so this takes ~30 Myr for a = 50 m
        let t = intrusion_cooling(1473.0, 573.0, 50.0, 1e-6, 1e15);
        assert!((t - 573.0).abs() < 1.0);
    }

    #[test]
    fn cooling_time_roundtrip() {
        let target = 800.0;
        let time = intrusion_cooling_time(1473.0, 573.0, target, 50.0, 1e-6).unwrap();
        let recovered = intrusion_cooling(1473.0, 573.0, 50.0, 1e-6, time);
        assert!((recovered - target).abs() < 0.1);
    }

    #[test]
    fn cooling_time_invalid_target() {
        // Target below country rock
        assert!(intrusion_cooling_time(1473.0, 573.0, 500.0, 50.0, 1e-6).is_none());
        // Target above magma
        assert!(intrusion_cooling_time(1473.0, 573.0, 1500.0, 50.0, 1e-6).is_none());
    }

    #[test]
    fn contact_aureole_at_contact() {
        // Jaeger: the contact peaks at the mean of magma and country rock
        // temperature (1.1.0 returned the magma temperature).
        let t = contact_aureole_temperature(0.0, 50.0, 1473.0, 573.0);
        assert!((t - 1023.0).abs() < 0.01);
    }

    #[test]
    fn contact_aureole_decays_with_distance() {
        let near = contact_aureole_temperature(10.0, 50.0, 1473.0, 573.0);
        let far = contact_aureole_temperature(100.0, 50.0, 1473.0, 573.0);
        assert!(near > far);
        assert!(far > 573.0);
    }

    // --- 1.1.1 audit regressions ---

    #[test]
    fn erf_accuracy() {
        // Reference values of erf
        for (x, e) in [
            (0.0, 0.0),
            (0.1, 0.112_462_916_018_284_9),
            (0.5, 0.520_499_877_813_046_5),
            (1.0, 0.842_700_792_949_714_9),
            (2.0, 0.995_322_265_018_952_7),
            (-1.0, -0.842_700_792_949_714_9),
        ] {
            assert!((erf(x) - e).abs() < 2e-7, "erf({x})");
        }
        for y in [0.01, 0.3, 0.5, 0.9, 0.999] {
            assert!((erf(erf_inv(y)) - y).abs() < 1e-12, "erf_inv({y})");
        }
        assert_eq!(erf(0.0), 0.0);
        // Tiny arguments stay monotonic and accurate: t ∝ 1/θ²
        let t9 = intrusion_cooling_time(1473.0, 573.0, 573.0 + 900.0 * 1e-9, 50.0, 1e-6).unwrap();
        let t12 = intrusion_cooling_time(1473.0, 573.0, 573.0 + 900.0 * 1e-12, 50.0, 1e-6).unwrap();
        assert!(t12 > t9);
        assert!((t12 / t9 / 1e6 - 1.0).abs() < 1e-2, "{}", t12 / t9);
    }

    #[test]
    fn intrusion_half_cooling_time() {
        // erf(a/(2√κt)) = 0.5 → t = a²/(4κ·0.476936²): 87 yr for a = 50 m
        // (1.1.0's exp(−π²κt/a²) gave 5.6 yr).
        let t = intrusion_cooling_time(1473.0, 573.0, 1023.0, 50.0, 1e-6).unwrap();
        let years = t / (365.25 * 86400.0);
        assert!((years - 87.1).abs() < 0.5, "{years}");
        let back = intrusion_cooling(1473.0, 573.0, 50.0, 1e-6, t);
        assert!((back - 1023.0).abs() < 1e-3);
        assert!(intrusion_cooling_time(1473.0, 573.0, 1023.0, 50.0, 0.0).is_none());
        assert!(intrusion_cooling_time(1473.0, 573.0, f64::NAN, 50.0, 1e-6).is_none());
        assert!(intrusion_cooling(1473.0, 573.0, 0.0, 1e-6, 1e9).is_nan());
    }

    #[test]
    fn aureole_peak_matches_numerical_maximum() {
        // Maximise Jaeger's T(d, t) over t numerically and compare.
        let (a, d, tm, tc) = (50.0, 120.0, 1473.0, 573.0);
        let mut best: f64 = 0.0;
        let mut u: f64 = 1e-5;
        while u < 1.0 {
            let f = 0.5 * (erf((2.0 * a + d) * u) - erf(d * u));
            best = best.max(f);
            u *= 1.001;
        }
        let peak = contact_aureole_temperature(d, a, tm, tc);
        assert!((peak - (tc + (tm - tc) * best)).abs() < 0.05, "{peak}");
        // Monotonic decrease away from the contact
        assert!(
            contact_aureole_temperature(10.0, a, tm, tc)
                > contact_aureole_temperature(200.0, a, tm, tc)
        );
        assert_eq!(contact_aureole_temperature(-5.0, a, tm, tc), tm);
        assert_eq!(contact_aureole_temperature(5.0, 0.0, tm, tc), tc);
    }

    #[test]
    fn facies_serde_roundtrip() {
        for f in [
            MetamorphicFacies::Zeolite,
            MetamorphicFacies::Greenschist,
            MetamorphicFacies::Amphibolite,
            MetamorphicFacies::Granulite,
            MetamorphicFacies::Blueschist,
            MetamorphicFacies::Eclogite,
            MetamorphicFacies::ContactHornfels,
        ] {
            let back: MetamorphicFacies =
                serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
            assert_eq!(f, back);
        }
    }
}
