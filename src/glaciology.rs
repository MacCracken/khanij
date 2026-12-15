//! Glacier and ice sheet dynamics — Glen's flow law, basal sliding, mass
//! balance, equilibrium line altitude, isostatic adjustment, and
//! depth-integrated ice velocity.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Ice density (kg/m³).
const RHO_ICE: f64 = 917.0;

/// Mantle density (kg/m³).
const RHO_MANTLE: f64 = 3300.0;

/// Gravitational acceleration (m/s²).
const G: f64 = 9.81;

/// Seconds per year (365.25 days).
const SECONDS_PER_YEAR: f64 = 365.25 * 24.0 * 3600.0;

/// Glen flow-law rate factor A* at the reference temperature T* = −10 °C
/// (Pa⁻³ s⁻¹), Cuffey & Paterson (2010), eq. 3.35 and Table 3.4.
const A_STAR: f64 = 3.5e-25;

/// Reference temperature T* for `A_STAR` (K).
const T_STAR_K: f64 = 263.15;

/// Creep activation energy below −10 °C (J/mol), Cuffey & Paterson (2010).
const Q_COLD: f64 = 6.0e4;

/// Creep activation energy above −10 °C (J/mol), Cuffey & Paterson (2010).
const Q_WARM: f64 = 11.5e4;

/// Gas constant (J/(mol·K)).
const R_GAS: f64 = 8.314;

/// Mantle relaxation wavelength used by [`isostatic_rebound_time`] (m):
/// the ~3000 km scale of a continental ice sheet.
const ICE_SHEET_WAVELENGTH_M: f64 = 3.0e6;

// ---------------------------------------------------------------------------
// GlacierType
// ---------------------------------------------------------------------------

/// Classification of glacier morphology.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let gt = GlacierType::Alpine;
/// assert_eq!(gt, GlacierType::Alpine);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum GlacierType {
    /// Alpine / valley glacier — confined by topography.
    Alpine,
    /// Continental ice sheet (e.g. Greenland, Antarctica).
    IceSheet,
    /// Ice cap — dome-shaped, smaller than an ice sheet.
    IceCap,
    /// Piedmont glacier — valley glacier that spreads onto a plain.
    Piedmont,
    /// Tidewater glacier — terminates in the ocean with calving.
    TideWater,
}

// ---------------------------------------------------------------------------
// Glen's flow law
// ---------------------------------------------------------------------------

/// Temperature-dependent flow-law rate factor *A* (Pa⁻³ s⁻¹, n = 3).
///
/// Cuffey & Paterson (2010) eq. 3.35:
/// A = A* · exp(−Q/R · (1/T − 1/T*)), A* = 3.5 × 10⁻²⁵ Pa⁻³ s⁻¹ at
/// T* = −10 °C, Q = 60 kJ/mol below −10 °C and 115 kJ/mol above (grain-
/// boundary processes near the melting point). Temperatures above 0 °C are
/// held at the melting point: A(0 °C) = 2.4 × 10⁻²⁴.
#[must_use]
fn flow_parameter_a(temperature_c: f64) -> f64 {
    if temperature_c.is_nan() {
        return f64::NAN; // `min(0.0)` below would turn it into 0 °C
    }
    let t_k = temperature_c.min(0.0) + 273.15;
    let q = if t_k < T_STAR_K { Q_COLD } else { Q_WARM };
    A_STAR * (-q / R_GAS * (1.0 / t_k - 1.0 / T_STAR_K)).exp()
}

/// Glen's flow law — compute the strain rate for a given deviatoric
/// stress, temperature, and flow-law exponent.
///
/// ε̇ = A(T) × τⁿ
///
/// A(T) follows Cuffey & Paterson (2010) and is calibrated for n = 3 (its
/// units are Pa⁻³ s⁻¹); other exponents need their own rate factor.
///
/// # Arguments
///
/// * `stress_pa` — deviatoric stress τ (Pa).
/// * `temperature_c` — ice temperature (°C).
/// * `n` — Glen exponent (commonly 3).
///
/// # Returns
///
/// Strain rate in s⁻¹.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let low = glen_flow_law(1e5, -10.0, 3.0);
/// let high = glen_flow_law(2e5, -10.0, 3.0);
/// assert!(high > low);
/// ```
#[must_use]
pub fn glen_flow_law(stress_pa: f64, temperature_c: f64, n: f64) -> f64 {
    let a = flow_parameter_a(temperature_c);
    a * stress_pa.powf(n)
}

// ---------------------------------------------------------------------------
// Basal sliding
// ---------------------------------------------------------------------------

/// Weertman-style basal sliding velocity.
///
/// v_b = k × τ_b^p / N^q
///
/// with p = 3, q = 1, k = 1 × 10⁻¹⁵ (SI).
///
/// # Arguments
///
/// * `basal_shear_stress` — basal shear stress τ_b (Pa).
/// * `effective_pressure` — effective pressure N = overburden − water
///   pressure (Pa). Must be > 0.
///
/// # Returns
///
/// Sliding velocity in m/s.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let v = basal_sliding_velocity(1e5, 1e6);
/// assert!(v > 0.0);
/// ```
#[must_use]
pub fn basal_sliding_velocity(basal_shear_stress: f64, effective_pressure: f64) -> f64 {
    const K: f64 = 1e-15;
    const P: f64 = 3.0;
    const Q: f64 = 1.0;

    if effective_pressure <= 0.0 {
        return 0.0;
    }

    K * basal_shear_stress.powf(P) / effective_pressure.powf(Q)
}

// ---------------------------------------------------------------------------
// Mass balance
// ---------------------------------------------------------------------------

/// Net glacier mass balance.
///
/// B = accumulation − ablation
///
/// # Returns
///
/// Mass balance in m/yr water equivalent.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let b = mass_balance(2.0, 1.5);
/// assert!((b - 0.5).abs() < 1e-10);
/// ```
#[must_use]
pub fn mass_balance(accumulation_m_yr: f64, ablation_m_yr: f64) -> f64 {
    accumulation_m_yr - ablation_m_yr
}

// ---------------------------------------------------------------------------
// Equilibrium line altitude
// ---------------------------------------------------------------------------

/// Simplified equilibrium line altitude (ELA).
///
/// ELA ≈ (summit + terminus) / 2
///
/// A rough first-order approximation assuming symmetric mass-balance
/// gradient.
///
/// # Returns
///
/// Altitude in metres.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let ela = equilibrium_line_altitude(4000.0, 2000.0);
/// assert!((ela - 3000.0).abs() < 1e-10);
/// ```
#[must_use]
pub fn equilibrium_line_altitude(summit_m: f64, terminus_m: f64) -> f64 {
    (summit_m + terminus_m) / 2.0
}

// ---------------------------------------------------------------------------
// Isostatic depression
// ---------------------------------------------------------------------------

/// Crustal depression under an ice load (isostatic equilibrium).
///
/// d = H_ice × (ρ_ice / ρ_mantle)
///
/// # Returns
///
/// Depression in metres.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let d = isostatic_depression(3000.0);
/// assert!((d - 3000.0 * 917.0 / 3300.0).abs() < 1e-6);
/// ```
#[must_use]
pub fn isostatic_depression(ice_thickness_m: f64) -> f64 {
    ice_thickness_m * (RHO_ICE / RHO_MANTLE)
}

// ---------------------------------------------------------------------------
// Isostatic rebound time
// ---------------------------------------------------------------------------

/// Viscous relaxation time of a surface load of wavelength λ on a mantle
/// half-space (Turcotte & Schubert 2014, eq. 6.94):
///
/// τ = 4π·η / (ρ_mantle · g · λ)
///
/// # Arguments
///
/// * `viscosity_pa_s` — mantle viscosity η (Pa·s), typically ~10²¹.
/// * `wavelength_m` — load wavelength λ (m).
///
/// # Returns
///
/// Relaxation (e-folding) time in years; NaN for non-positive wavelength.
///
/// # Examples
///
/// ```
/// # use khanij::glaciology::isostatic_relaxation_time;
/// // Fennoscandia: η = 10²¹ Pa·s, λ ≈ 3000 km → ~4 kyr
/// let t = isostatic_relaxation_time(1e21, 3.0e6);
/// assert!(t > 3_000.0 && t < 5_000.0);
/// ```
#[must_use]
pub fn isostatic_relaxation_time(viscosity_pa_s: f64, wavelength_m: f64) -> f64 {
    if wavelength_m.is_nan() || wavelength_m <= 0.0 {
        return f64::NAN;
    }
    let tau_seconds = 4.0 * std::f64::consts::PI * viscosity_pa_s / (RHO_MANTLE * G * wavelength_m);
    tau_seconds / SECONDS_PER_YEAR
}

/// Isostatic rebound relaxation time after deglaciation of a continental
/// ice sheet.
///
/// [`isostatic_relaxation_time`] at an ice-sheet wavelength of 3000 km:
/// τ = 4πη / (ρ_mantle · g · 3000 km), about 4.1 kyr for η = 10²¹ Pa·s,
/// consistent with the ~4–5 kyr observed for Fennoscandia and Laurentia.
/// (1.1.0 used η / (ρ g · 100 m), which gave 9.8 Myr.)
///
/// # Arguments
///
/// * `depression_m` — current depression (unused: the relaxation time of a
///   linear viscous mantle does not depend on amplitude).
/// * `viscosity_pa_s` — mantle viscosity η (Pa·s), typically ~10²¹.
///
/// # Returns
///
/// Relaxation time in years.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let t = isostatic_rebound_time(100.0, 1e21);
/// assert!((t - 4_100.0).abs() < 100.0);
/// ```
#[must_use]
pub fn isostatic_rebound_time(_depression_m: f64, viscosity_pa_s: f64) -> f64 {
    isostatic_relaxation_time(viscosity_pa_s, ICE_SHEET_WAVELENGTH_M)
}

// ---------------------------------------------------------------------------
// Depth-integrated ice velocity
// ---------------------------------------------------------------------------

/// Surface velocity from internal deformation in the shallow-ice
/// approximation (the result of integrating Glen's law over depth).
///
/// u_s = (2 A / (n + 1)) × (ρ g sin α)ⁿ × H^(n+1)
///
/// This is the velocity at the ice surface, excluding basal sliding. The
/// depth-averaged velocity is (n + 1)/(n + 2) = 0.8 of it, and the ice flux
/// per unit width is the depth average × H.
///
/// Uses n = 3 and temperature-dependent A.
///
/// # Arguments
///
/// * `surface_slope` — surface slope angle α (radians).
/// * `thickness_m` — ice thickness H (m).
/// * `temperature_c` — ice temperature (°C).
///
/// # Returns
///
/// Surface deformation velocity in m/yr.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let v = ice_velocity_depth_integrated(0.05, 500.0, -10.0);
/// assert!(v > 0.0);
/// ```
#[must_use]
pub fn ice_velocity_depth_integrated(
    surface_slope: f64,
    thickness_m: f64,
    temperature_c: f64,
) -> f64 {
    let n: f64 = 3.0;
    let a = flow_parameter_a(temperature_c);

    let driving_stress = RHO_ICE * G * surface_slope.sin();
    let velocity_m_s = (2.0 * a / (n + 1.0)) * driving_stress.powf(n) * thickness_m.powf(n + 1.0);

    velocity_m_s * SECONDS_PER_YEAR
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-12;

    // -- Glen's flow law --

    #[test]
    fn glen_flow_law_increases_with_stress() {
        let low = glen_flow_law(1e5, -10.0, 3.0);
        let high = glen_flow_law(2e5, -10.0, 3.0);
        assert!(high > low, "strain rate should increase with stress");
    }

    #[test]
    fn glen_flow_law_increases_with_temperature() {
        let cold = glen_flow_law(1e5, -20.0, 3.0);
        let warm = glen_flow_law(1e5, -10.0, 3.0);
        assert!(warm > cold, "strain rate should increase with temperature");
    }

    #[test]
    fn glen_flow_law_reference_value() {
        // At T = -10 °C and n = 3, A should be exactly A*.
        let rate = glen_flow_law(1.0, -10.0, 3.0);
        assert!(
            (rate / A_STAR - 1.0).abs() < 1e-12,
            "A(T*) × 1^3 should equal A*"
        );
    }

    #[test]
    fn glen_flow_law_zero_stress() {
        let rate = glen_flow_law(0.0, -10.0, 3.0);
        assert!(
            rate.abs() < EPS,
            "zero stress should yield zero strain rate"
        );
    }

    // -- Basal sliding --

    #[test]
    fn basal_sliding_positive() {
        let v = basal_sliding_velocity(1e5, 1e6);
        assert!(v > 0.0, "sliding velocity should be positive");
    }

    #[test]
    fn basal_sliding_increases_with_stress() {
        let v_low = basal_sliding_velocity(1e5, 1e6);
        let v_high = basal_sliding_velocity(2e5, 1e6);
        assert!(
            v_high > v_low,
            "velocity should increase with basal shear stress"
        );
    }

    #[test]
    fn basal_sliding_zero_effective_pressure() {
        let v = basal_sliding_velocity(1e5, 0.0);
        assert!(v.abs() < EPS, "zero effective pressure should return 0");
    }

    // -- Mass balance --

    #[test]
    fn mass_balance_positive_when_accumulation_exceeds_ablation() {
        let b = mass_balance(2.0, 1.5);
        assert!((b - 0.5).abs() < EPS);
    }

    #[test]
    fn mass_balance_negative_when_ablation_exceeds() {
        let b = mass_balance(1.0, 3.0);
        assert!(b < 0.0);
    }

    // -- ELA --

    #[test]
    fn ela_midpoint() {
        let ela = equilibrium_line_altitude(4000.0, 2000.0);
        assert!((ela - 3000.0).abs() < EPS);
    }

    // -- Isostatic depression --

    #[test]
    fn isostatic_depression_proportional() {
        let d = isostatic_depression(3000.0);
        let expected = 3000.0 * (917.0 / 3300.0);
        assert!((d - expected).abs() < 1e-6);
    }

    #[test]
    fn isostatic_depression_zero_ice() {
        let d = isostatic_depression(0.0);
        assert!(d.abs() < EPS);
    }

    // -- Isostatic rebound time --

    #[test]
    fn rebound_time_positive() {
        let t = isostatic_rebound_time(100.0, 1e21);
        assert!(t > 0.0, "rebound time should be positive");
    }

    #[test]
    fn rebound_time_increases_with_viscosity() {
        let t_low = isostatic_rebound_time(100.0, 1e20);
        let t_high = isostatic_rebound_time(100.0, 1e21);
        assert!(
            t_high > t_low,
            "higher viscosity should yield longer rebound time"
        );
    }

    // -- Ice velocity --

    #[test]
    fn velocity_positive_for_downslope() {
        let v = ice_velocity_depth_integrated(0.05, 500.0, -10.0);
        assert!(v > 0.0, "downslope flow should yield positive velocity");
    }

    #[test]
    fn velocity_increases_with_thickness() {
        let v_thin = ice_velocity_depth_integrated(0.05, 200.0, -10.0);
        let v_thick = ice_velocity_depth_integrated(0.05, 500.0, -10.0);
        assert!(v_thick > v_thin, "thicker ice should flow faster");
    }

    // -- GlacierType --

    #[test]
    fn glacier_type_roundtrip_serde() {
        let gt = GlacierType::TideWater;
        let json = serde_json::to_string(&gt).unwrap();
        let back: GlacierType = serde_json::from_str(&json).unwrap();
        assert_eq!(gt, back);
    }

    #[test]
    fn rate_factor_matches_cuffey_paterson_table() {
        // Cuffey & Paterson (2010) Table 3.4 (Pa⁻³ s⁻¹); 1.1.0 was 2–58× high.
        for (t_c, a_ref) in [
            (0.0, 2.4e-24),
            (-2.0, 1.7e-24),
            (-5.0, 9.3e-25),
            (-10.0, 3.5e-25),
            (-15.0, 2.1e-25),
            (-20.0, 1.2e-25),
            (-30.0, 3.7e-26),
            (-40.0, 1.0e-26),
            (-50.0, 2.6e-27),
        ] {
            let a = flow_parameter_a(t_c);
            assert!(
                (a / a_ref - 1.0).abs() < 0.05,
                "{t_c} °C: {a:e} vs {a_ref:e}"
            );
        }
        // Held at the melting point above 0 °C
        assert_eq!(flow_parameter_a(5.0), flow_parameter_a(0.0));
        assert!(flow_parameter_a(f64::NAN).is_nan());
        assert!(ice_velocity_depth_integrated(0.05, 500.0, f64::NAN).is_nan());
    }

    #[test]
    fn surface_velocity_with_cp_rate_factor() {
        // 2A/(n+1)·(ρg sinα)³·H⁴ at −10 °C, α = 0.05, H = 500 m → ~31 m/yr
        let v = ice_velocity_depth_integrated(0.05, 500.0, -10.0);
        assert!((v - 31.4).abs() < 0.5, "{v}");
    }

    #[test]
    fn rebound_time_order_of_kyr() {
        let t = isostatic_rebound_time(300.0, 1e21);
        assert!(t > 3_000.0 && t < 6_000.0, "{t}");
        assert!(isostatic_relaxation_time(1e21, 0.0).is_nan());
        // Shorter wavelengths relax more slowly
        assert!(isostatic_relaxation_time(1e21, 1e6) > isostatic_relaxation_time(1e21, 3e6));
    }
}
