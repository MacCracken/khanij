//! Rock mechanics — seismic velocities, failure criteria, elastic properties,
//! and slope stability powered by the dravya materials science crate.
//!
//! Requires the `mechanics` feature.
//!
//! # Sign conventions
//!
//! Functions that take a dravya [`StressTensor`] use **dravya's convention:
//! tension positive, compression negative** (so a rock under 100 MPa of
//! confinement is `StressTensor::hydrostatic_state(-100e6)`), matching
//! `dravya::yield_criteria::drucker_prager_check`. Functions that take scalar
//! normal stresses or confining pressures (`mohr_coulomb_strength`,
//! `classify_failure_mode`) use the geomechanics convention, **compression
//! positive**.
//!
//! # Rock presets
//!
//! The `*_material()` presets use static (laboratory) Young's moduli, so
//! the velocities derived from them run 10–25 % below field seismic values
//! (dynamic moduli are higher). `yield_strength` holds the uniaxial
//! compressive strength. `ultimate_tensile_strength` is set just above it
//! only because dravya's `Material` requires UTS ≥ yield; it is **not** the
//! rock's tensile strength, which is roughly a tenth of the UCS (granite
//! ~10 MPa).

use dravya::{Material, StressTensor};

// ---------------------------------------------------------------------------
// Rock elastic property presets
// ---------------------------------------------------------------------------

/// Create a dravya `Material` with typical granite elastic properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = granite_material();
/// assert!((mat.density - 2700.0).abs() < 1.0);
/// ```
#[must_use]
pub fn granite_material() -> Material {
    Material {
        name: "Granite".into(),
        youngs_modulus: 50e9,
        poisson_ratio: 0.25,
        yield_strength: 150e6,
        ultimate_tensile_strength: 170e6,
        density: 2700.0,
        thermal_expansion: 8e-6,
    }
}

/// Create a dravya `Material` with typical basalt elastic properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = basalt_material();
/// assert!((mat.density - 3000.0).abs() < 1.0);
/// ```
#[must_use]
pub fn basalt_material() -> Material {
    Material {
        name: "Basalt".into(),
        youngs_modulus: 70e9,
        poisson_ratio: 0.27,
        yield_strength: 200e6,
        ultimate_tensile_strength: 250e6,
        density: 3000.0,
        thermal_expansion: 6e-6,
    }
}

/// Create a dravya `Material` with typical limestone elastic properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = limestone_material();
/// assert!((mat.density - 2500.0).abs() < 1.0);
/// ```
#[must_use]
pub fn limestone_material() -> Material {
    Material {
        name: "Limestone".into(),
        youngs_modulus: 30e9,
        poisson_ratio: 0.30,
        yield_strength: 60e6,
        ultimate_tensile_strength: 80e6,
        density: 2500.0,
        thermal_expansion: 8e-6,
    }
}

/// Create a dravya `Material` with typical sandstone elastic properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = sandstone_material();
/// assert!((mat.density - 2300.0).abs() < 1.0);
/// ```
#[must_use]
pub fn sandstone_material() -> Material {
    Material {
        name: "Sandstone".into(),
        youngs_modulus: 15e9,
        poisson_ratio: 0.20,
        yield_strength: 40e6,
        ultimate_tensile_strength: 50e6,
        density: 2300.0,
        thermal_expansion: 11e-6,
    }
}

/// Create a dravya `Material` with typical marble elastic properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = marble_material();
/// assert!((mat.density - 2700.0).abs() < 1.0);
/// ```
#[must_use]
pub fn marble_material() -> Material {
    Material {
        name: "Marble".into(),
        youngs_modulus: 55e9,
        poisson_ratio: 0.25,
        yield_strength: 80e6,
        ultimate_tensile_strength: 100e6,
        density: 2700.0,
        thermal_expansion: 7e-6,
    }
}

/// Create a dravya `Material` with typical shale elastic properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = shale_material();
/// assert!((mat.density - 2400.0).abs() < 1.0);
/// ```
#[must_use]
pub fn shale_material() -> Material {
    Material {
        name: "Shale".into(),
        youngs_modulus: 10e9,
        poisson_ratio: 0.25,
        yield_strength: 30e6,
        ultimate_tensile_strength: 40e6,
        density: 2400.0,
        thermal_expansion: 10e-6,
    }
}

/// Create a dravya `Material` with typical quartzite elastic properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = quartzite_material();
/// assert!((mat.density - 2650.0).abs() < 1.0);
/// ```
#[must_use]
pub fn quartzite_material() -> Material {
    Material {
        name: "Quartzite".into(),
        youngs_modulus: 80e9,
        poisson_ratio: 0.15,
        yield_strength: 250e6,
        ultimate_tensile_strength: 300e6,
        density: 2650.0,
        thermal_expansion: 12e-6,
    }
}

/// Create a dravya `Material` with typical gneiss elastic properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = gneiss_material();
/// assert!((mat.density - 2700.0).abs() < 1.0);
/// ```
#[must_use]
pub fn gneiss_material() -> Material {
    Material {
        name: "Gneiss".into(),
        youngs_modulus: 60e9,
        poisson_ratio: 0.25,
        yield_strength: 160e6,
        ultimate_tensile_strength: 200e6,
        density: 2700.0,
        thermal_expansion: 7e-6,
    }
}

// ---------------------------------------------------------------------------
// Seismic velocities
// ---------------------------------------------------------------------------

/// P-wave (compressional) velocity from rock material properties.
///
/// Vp = √((K + 4G/3) / ρ)
///
/// Returns velocity in m/s.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let vp = p_wave_velocity(&granite_material());
/// assert!(vp > 4000.0 && vp < 7000.0);
/// ```
#[must_use]
pub fn p_wave_velocity(material: &Material) -> f64 {
    let k = material.bulk_modulus();
    let g = material.shear_modulus();
    ((k + 4.0 * g / 3.0) / material.density).sqrt()
}

/// S-wave (shear) velocity from rock material properties.
///
/// Vs = √(G / ρ)
///
/// Returns velocity in m/s.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let vs = s_wave_velocity(&granite_material());
/// assert!(vs > 2500.0 && vs < 4000.0);
/// ```
#[must_use]
pub fn s_wave_velocity(material: &Material) -> f64 {
    (material.shear_modulus() / material.density).sqrt()
}

/// Vp/Vs ratio — diagnostic for rock type and fluid content.
///
/// - Dry rock: ~1.5-1.7
/// - Saturated rock: ~1.7-2.0
/// - Unconsolidated sediment: > 2.0
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let ratio = vp_vs_ratio(&granite_material());
/// assert!(ratio > 1.5 && ratio < 2.5);
/// ```
#[must_use]
pub fn vp_vs_ratio(material: &Material) -> f64 {
    let vp = p_wave_velocity(material);
    let vs = s_wave_velocity(material);
    if vs > 0.0 { vp / vs } else { f64::INFINITY }
}

/// Poisson's ratio from Vp/Vs ratio.
///
/// ν = (R² - 2) / (2(R² - 1))  where R = Vp/Vs
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = granite_material();
/// let vp = p_wave_velocity(&mat);
/// let vs = s_wave_velocity(&mat);
/// let nu = poisson_from_velocities(vp, vs).unwrap();
/// assert!((nu - 0.25).abs() < 0.01);
/// ```
#[must_use]
pub fn poisson_from_velocities(vp: f64, vs: f64) -> Option<f64> {
    if vs <= 0.0 {
        return None;
    }
    let r2 = (vp / vs).powi(2);
    if r2 <= 1.0 {
        return None;
    }
    Some((r2 - 2.0) / (2.0 * (r2 - 1.0)))
}

// ---------------------------------------------------------------------------
// Mohr-Coulomb failure
// ---------------------------------------------------------------------------

/// Mohr-Coulomb shear strength of a rock at a given normal stress.
///
/// τ = c + σ_n · tan(φ)
///
/// - `cohesion`: c in Pa
/// - `friction_angle_rad`: φ in radians (typical rock: 30-45°)
/// - `normal_stress`: σ_n in Pa (compressive positive)
///
/// Returns shear strength τ in Pa.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let tau = mohr_coulomb_strength(10e6, std::f64::consts::FRAC_PI_6, 50e6);
/// assert!(tau > 10e6);
/// ```
#[must_use]
pub fn mohr_coulomb_strength(cohesion: f64, friction_angle_rad: f64, normal_stress: f64) -> f64 {
    cohesion + normal_stress * friction_angle_rad.tan()
}

/// Greatest and least principal stresses of a dravya (tension-positive)
/// tensor as compression-positive values: `(σ1, σ3)` with σ1 ≥ σ3.
#[inline]
fn compressive_principals(stress: &StressTensor) -> (f64, f64) {
    let p = stress.principal_stresses(); // tension positive, descending
    (-p[2], -p[0])
}

/// Mohr-Coulomb shear strength and applied shear on the critical plane:
/// `(c·cosφ + σm·sinφ, (σ1 − σ3)/2)` with σm = (σ1 + σ3)/2, compression
/// positive. The criterion is met when the Mohr circle of radius
/// (σ1 − σ3)/2 touches the envelope τ = c + σ_n·tanφ.
#[inline]
fn mohr_coulomb_radii(stress: &StressTensor, cohesion: f64, friction_angle_rad: f64) -> (f64, f64) {
    let (s1, s3) = compressive_principals(stress);
    let (sin_phi, cos_phi) = friction_angle_rad.sin_cos();
    let strength = cohesion * cos_phi + 0.5 * (s1 + s3) * sin_phi;
    (strength, 0.5 * (s1 - s3))
}

/// Check if a stress state exceeds the Mohr-Coulomb failure criterion.
///
/// Uses the principal stresses: failure when
/// (σ1 − σ3)/2 ≥ c·cosφ + ((σ1 + σ3)/2)·sinφ (compression positive), i.e.
/// when the Mohr circle crosses the envelope, or when the mean stress is so
/// tensile that the envelope has no strength left. The tensor follows
/// dravya's convention, **tension positive** (see the module docs).
/// Returns `true` if the rock has failed, i.e. exactly when
/// [`mohr_coulomb_safety_factor`] is below 1.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// # use dravya::StressTensor;
/// use std::f64::consts::FRAC_PI_6;
/// // 100 MPa uniaxial compression exceeds UCS = 2c·cosφ/(1 − sinφ) = 34.6 MPa
/// let ucs_test = StressTensor::new(-100e6, 0.0, 0.0, 0.0, 0.0, 0.0);
/// assert!(mohr_coulomb_failure(&ucs_test, 10e6, FRAC_PI_6));
/// // The same rock under 100 MPa confinement and 20 MPa extra axial load holds
/// let confined = StressTensor::new(-120e6, -100e6, -100e6, 0.0, 0.0, 0.0);
/// assert!(!mohr_coulomb_failure(&confined, 10e6, FRAC_PI_6));
/// ```
#[must_use]
pub fn mohr_coulomb_failure(stress: &StressTensor, cohesion: f64, friction_angle_rad: f64) -> bool {
    // Defined through the factor of safety so the two always agree.
    mohr_coulomb_safety_factor(stress, cohesion, friction_angle_rad) < 1.0
}

/// Mohr-Coulomb factor of safety.
///
/// FoS = (c·cosφ + σm·sinφ) / ((σ1 − σ3)/2): the ratio of the Mohr circle
/// radius the rock can sustain at its mean stress σm = (σ1 + σ3)/2 to the
/// applied radius (compression positive). The tensor follows dravya's
/// convention, **tension positive**. Returns 0 when the available strength
/// is negative (tension past the envelope's apex, sheared or not) and
/// `f64::INFINITY` for a hydrostatic state the envelope can sustain.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// # use dravya::StressTensor;
/// use std::f64::consts::FRAC_PI_6;
/// let stress = StressTensor::new(5e6, 5e6, 5e6, 0.0, 0.0, 0.0);
/// let fos = mohr_coulomb_safety_factor(&stress, 10e6, FRAC_PI_6);
/// assert!(fos > 1.0);
/// let confined = StressTensor::new(-120e6, -100e6, -100e6, 0.0, 0.0, 0.0);
/// let fos = mohr_coulomb_safety_factor(&confined, 10e6, FRAC_PI_6);
/// assert!((fos - 6.37).abs() < 0.01);
/// ```
#[must_use]
pub fn mohr_coulomb_safety_factor(
    stress: &StressTensor,
    cohesion: f64,
    friction_angle_rad: f64,
) -> f64 {
    let (strength, tau) = mohr_coulomb_radii(stress, cohesion, friction_angle_rad);
    if strength < 0.0 {
        return 0.0;
    }
    if tau <= 0.0 {
        return f64::INFINITY;
    }
    strength / tau
}

/// Convert Mohr-Coulomb parameters to Drucker-Prager parameters
/// for use with dravya's `drucker_prager_check`.
///
/// Returns `(alpha, k)` for the Drucker-Prager yield surface. dravya fits the
/// **outer cone** (compression meridian): α = 2 sinφ / (√3 (3 − sinφ)),
/// k = 6c cosφ / (√3 (3 − sinφ)). It matches Mohr-Coulomb in triaxial
/// compression and overestimates strength elsewhere (φ = 30°, c = 10 MPa:
/// k = 12.0 MPa vs 8.6 MPa for the extension cone and 8.3 MPa for plane
/// strain), so it is unconservative outside triaxial compression.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let (alpha, k) = mohr_coulomb_to_drucker_prager(std::f64::consts::FRAC_PI_6, 10e6);
/// assert!(alpha > 0.0);
/// assert!(k > 0.0);
/// ```
#[must_use]
pub fn mohr_coulomb_to_drucker_prager(friction_angle_rad: f64, cohesion: f64) -> (f64, f64) {
    dravya::yield_criteria::drucker_prager_from_mohr_coulomb(friction_angle_rad, cohesion)
}

// ---------------------------------------------------------------------------
// Brittle-ductile transition
// ---------------------------------------------------------------------------

/// Failure mode of rock under given stress conditions.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mode = classify_failure_mode(5e6, 100e6, 10e6,
///     std::f64::consts::FRAC_PI_6, 150e6);
/// assert_eq!(mode, FailureMode::Brittle);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FailureMode {
    /// Rock fractures along planes (shallow, low confining pressure).
    Brittle,
    /// Rock deforms plastically (deep, high confining pressure).
    Ductile,
    /// Stress is below failure threshold.
    Stable,
}

/// Differential stress σ1 − σ3 at Mohr-Coulomb failure for confining
/// pressure σ3 (compression positive): 2(c·cosφ + σ3·sinφ)/(1 − sinφ).
#[inline]
fn mohr_coulomb_differential_strength(
    confining_pressure: f64,
    cohesion: f64,
    friction_angle_rad: f64,
) -> f64 {
    let (sin_phi, cos_phi) = friction_angle_rad.sin_cos();
    2.0 * (cohesion * cos_phi + confining_pressure * sin_phi) / (1.0 - sin_phi)
}

/// Classify failure mode based on confining pressure and material properties.
///
/// The rock fails when the differential stress reaches the lower of two
/// limits: the Mohr-Coulomb (brittle) strength
/// Δσ_f = 2(c·cosφ + σ3·sinφ)/(1 − sinφ), which grows with confinement, and
/// the plastic yield strength σ_y. Whichever limit is lower decides the
/// mode: brittle at low confinement, ductile once Δσ_f exceeds σ_y
/// (the Goetze / brittle–ductile transition).
///
/// - `confining_pressure`: σ₃ in Pa (compression positive)
/// - `differential_stress`: (σ₁ - σ₃) in Pa
/// - `cohesion`: Mohr-Coulomb cohesion in Pa
/// - `friction_angle_rad`: Mohr-Coulomb friction angle in radians
/// - `yield_strength`: von Mises yield strength in Pa
///
/// NaN inputs give `Stable`.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// use std::f64::consts::FRAC_PI_6;
/// let mode = classify_failure_mode(50e6, 10e6, 10e6, FRAC_PI_6, 150e6);
/// assert_eq!(mode, FailureMode::Stable);
/// // Unconfined: brittle, even though the load also exceeds σ_y
/// let mode = classify_failure_mode(0.0, 200e6, 10e6, FRAC_PI_6, 150e6);
/// assert_eq!(mode, FailureMode::Brittle);
/// // Deep: MC strength (1.03 GPa) exceeds σ_y, so the rock flows
/// let mode = classify_failure_mode(500e6, 200e6, 10e6, FRAC_PI_6, 150e6);
/// assert_eq!(mode, FailureMode::Ductile);
/// ```
#[must_use]
pub fn classify_failure_mode(
    confining_pressure: f64,
    differential_stress: f64,
    cohesion: f64,
    friction_angle_rad: f64,
    yield_strength: f64,
) -> FailureMode {
    let brittle_limit =
        mohr_coulomb_differential_strength(confining_pressure, cohesion, friction_angle_rad);
    // `f64::min` would drop a NaN limit, so check for it explicitly.
    if brittle_limit.is_nan()
        || yield_strength.is_nan()
        || differential_stress.is_nan()
        || differential_stress < brittle_limit.min(yield_strength)
    {
        FailureMode::Stable
    } else if brittle_limit <= yield_strength {
        FailureMode::Brittle
    } else {
        FailureMode::Ductile
    }
}

/// Estimate the brittle-ductile transition depth for a given rock type.
///
/// The depth at which the Mohr-Coulomb differential strength, with
/// lithostatic confinement σ3 = ρ·g·z, reaches the yield strength σ_y:
///
/// 2(c·cosφ + ρgz·sinφ)/(1 − sinφ) = σ_y
/// ⇒ z = (σ_y(1 − sinφ)/2 − c·cosφ) / (ρ·g·sinφ)
///
/// - `material`: rock material properties
/// - `cohesion`: Mohr-Coulomb c in Pa
/// - `friction_angle_rad`: Mohr-Coulomb φ in radians
/// - `gravity`: m/s² (9.81)
///
/// Returns depth in metres: 0 when the rock is ductile from the surface,
/// `f64::INFINITY` when its brittle strength never reaches σ_y (φ ≤ 0 or
/// g ≤ 0 with 2c < σ_y), NaN for NaN input.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let depth = brittle_ductile_transition_depth(
///     &granite_material(), 10e6, std::f64::consts::FRAC_PI_6, 9.81);
/// assert!((depth - 2178.0).abs() < 5.0);
/// ```
#[must_use]
pub fn brittle_ductile_transition_depth(
    material: &Material,
    cohesion: f64,
    friction_angle_rad: f64,
    gravity: f64,
) -> f64 {
    let (sin_phi, cos_phi) = friction_angle_rad.sin_cos();
    let numerator = material.yield_strength * (1.0 - sin_phi) / 2.0 - cohesion * cos_phi;
    let denominator = material.density * gravity * sin_phi;
    if numerator.is_nan() || denominator.is_nan() {
        return f64::NAN;
    }
    if numerator <= 0.0 {
        return 0.0; // yields before it can fracture, even at the surface
    }
    if denominator <= 0.0 {
        return f64::INFINITY; // brittle strength never grows to σ_y
    }
    numerator / denominator
}

// ---------------------------------------------------------------------------
// Slope stability
// ---------------------------------------------------------------------------

/// Factor of safety for an infinite slope (simplified Mohr-Coulomb).
///
/// FoS = (c + γ·z·cos²α·tan(φ)) / (γ·z·sinα·cosα)
///
/// - `cohesion`: c in Pa
/// - `friction_angle_rad`: φ in radians
/// - `unit_weight`: γ = ρ·g in N/m³
/// - `depth_m`: z, depth to failure plane in metres
/// - `slope_angle_rad`: α, slope angle in radians
///
/// Returns the factor of safety (> 1.0 = stable).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let fos = infinite_slope_safety_factor(
///     10e3, std::f64::consts::FRAC_PI_6, 26_500.0, 5.0,
///     30.0_f64.to_radians());
/// assert!(fos > 0.0);
/// ```
#[must_use]
pub fn infinite_slope_safety_factor(
    cohesion: f64,
    friction_angle_rad: f64,
    unit_weight: f64,
    depth_m: f64,
    slope_angle_rad: f64,
) -> f64 {
    let sin_a = slope_angle_rad.sin();
    let cos_a = slope_angle_rad.cos();
    let driving = unit_weight * depth_m * sin_a * cos_a;
    if driving <= 0.0 {
        // A cohesionless slope's FoS is tanφ/tanα at any depth
        if cohesion == 0.0 && sin_a * cos_a > 0.0 {
            return friction_angle_rad.tan() / slope_angle_rad.tan();
        }
        return f64::INFINITY;
    }
    let resisting = cohesion + unit_weight * depth_m * cos_a.powi(2) * friction_angle_rad.tan();
    resisting / driving
}

// ---------------------------------------------------------------------------
// Seismic velocity-depth profile (requires mechanics)
// ---------------------------------------------------------------------------

/// Seismic P-wave velocity at depth, accounting for temperature effects.
///
/// Velocity decreases with temperature as elastic moduli soften:
/// Vp(T) = Vp_0 × (1 - α·(T - T_ref))
///
/// where α = 6.5 × 10⁻⁵ per °C: dVp/dT ≈ −0.39 m/s per °C for crustal rocks
/// (Christensen & Mooney 1995) relative to Vp ≈ 6 km/s. The correction is
/// floored at 50 % of Vp_0; NaN temperature gives NaN.
///
/// - `material`: rock material properties
/// - `temperature_c`: temperature at depth in °C
/// - `reference_temp_c`: reference temperature (typically 20°C)
///
/// Requires the `mechanics` feature (thermodynamics optional — caller provides T).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = granite_material();
/// let hot = p_wave_at_temperature(&mat, 500.0, 20.0);
/// let cold = p_wave_at_temperature(&mat, 20.0, 20.0);
/// assert!(hot < cold);
/// ```
#[must_use]
pub fn p_wave_at_temperature(
    material: &Material,
    temperature_c: f64,
    reference_temp_c: f64,
) -> f64 {
    let vp0 = p_wave_velocity(material);
    let correction = 1.0 - VP_TEMPERATURE_COEFF * (temperature_c - reference_temp_c);
    vp0 * nan_aware_floor(correction, 0.5) // never reduce below 50% of reference
}

/// Seismic S-wave velocity at depth with temperature correction.
///
/// Vs(T) = Vs_0 × (1 − α·(T − T_ref)) with α = 8 × 10⁻⁵ per °C
/// (dVs/dT ≈ −0.2 to −0.4 m/s per °C; Christensen 1979), floored at 50 %.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mat = granite_material();
/// let hot = s_wave_at_temperature(&mat, 500.0, 20.0);
/// let cold = s_wave_at_temperature(&mat, 20.0, 20.0);
/// assert!(hot < cold);
/// ```
#[must_use]
pub fn s_wave_at_temperature(
    material: &Material,
    temperature_c: f64,
    reference_temp_c: f64,
) -> f64 {
    let vs0 = s_wave_velocity(material);
    let correction = 1.0 - VS_TEMPERATURE_COEFF * (temperature_c - reference_temp_c);
    vs0 * nan_aware_floor(correction, 0.5)
}

/// Relative P-wave velocity change per °C (Christensen & Mooney 1995).
const VP_TEMPERATURE_COEFF: f64 = 6.5e-5;

/// Relative S-wave velocity change per °C (Christensen 1979).
const VS_TEMPERATURE_COEFF: f64 = 8.0e-5;

/// Upper limit on `steps` in [`velocity_depth_profile`].
pub const MAX_PROFILE_STEPS: usize = 100_000;

/// `x.max(floor)`, but NaN stays NaN.
#[inline]
fn nan_aware_floor(x: f64, floor: f64) -> f64 {
    if x.is_nan() { x } else { x.max(floor) }
}

/// Build a velocity-depth profile.
///
/// Includes only the temperature effect. Real crustal velocities increase
/// with depth in the upper ~10 km as pressure closes cracks, which this
/// profile does not model, so it is not a substitute for a crustal velocity
/// model.
///
/// - `material`: rock material properties
/// - `surface_temp_c`: surface temperature in °C
/// - `gradient_c_per_km`: geothermal gradient (typical: 25°C/km)
/// - `max_depth_km`: maximum depth in km
/// - `steps`: number of depth intervals (capped at [`MAX_PROFILE_STEPS`])
///
/// Returns `steps + 1` points `(depth_km, Vp_m_s, Vs_m_s)` from the surface
/// to `max_depth_km`; `steps = 0` gives the surface point only.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let profile = velocity_depth_profile(&granite_material(), 15.0, 25.0, 30.0, 5);
/// assert_eq!(profile.len(), 6);
/// ```
#[must_use]
pub fn velocity_depth_profile(
    material: &Material,
    surface_temp_c: f64,
    gradient_c_per_km: f64,
    max_depth_km: f64,
    steps: usize,
) -> Vec<(f64, f64, f64)> {
    let steps = steps.min(MAX_PROFILE_STEPS);
    let step_size = if steps == 0 {
        0.0
    } else {
        max_depth_km / steps as f64
    };
    (0..=steps)
        .map(|i| {
            let depth = step_size * i as f64;
            let temp = surface_temp_c + gradient_c_per_km * depth;
            let vp = p_wave_at_temperature(material, temp, surface_temp_c);
            let vs = s_wave_at_temperature(material, temp, surface_temp_c);
            (depth, vp, vs)
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Weathering-mechanics feedback
// ---------------------------------------------------------------------------

/// Degraded material properties after weathering.
///
/// Weathering reduces Young's modulus, yield strength, and increases effective
/// porosity. The `weathering_fraction` (0.0 = fresh, 1.0 = fully weathered)
/// controls the degradation.
///
/// Returns a new `Material` with reduced mechanical properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let fresh = granite_material();
/// let degraded = weathered_material(&fresh, 0.5);
/// assert!(degraded.youngs_modulus < fresh.youngs_modulus);
/// ```
#[must_use]
pub fn weathered_material(material: &Material, weathering_fraction: f64) -> Material {
    let w = weathering_fraction.clamp(0.0, 1.0);
    Material {
        name: format!("{} (weathered {:.0}%)", material.name, w * 100.0).into(),
        youngs_modulus: material.youngs_modulus * (1.0 - 0.9 * w), // up to 90% reduction
        // slight increase, kept below 0.49 so the bulk modulus stays positive
        poisson_ratio: (material.poisson_ratio * (1.0 + 0.3 * w)).min(0.49),
        yield_strength: material.yield_strength * (1.0 - 0.95 * w), // nearly total loss
        ultimate_tensile_strength: material.ultimate_tensile_strength * (1.0 - 0.95 * w),
        density: material.density * (1.0 - 0.15 * w), // slight decrease
        thermal_expansion: material.thermal_expansion * (1.0 + 0.5 * w), // increase
    }
}

/// Estimate how many years of weathering until rock fails under its own weight.
///
/// Finds when the degraded yield strength falls below the lithostatic stress
/// at a given depth.
///
/// - `material`: fresh rock properties
/// - `depth_m`: depth of interest in metres
/// - `gravity`: m/s² (9.81)
/// - `weathering_rate`: fraction weathered per year (e.g., 1e-6 for slow granite)
///
/// Returns time to failure in years, or `None` if the rock can sustain the load
/// indefinitely.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let t = time_to_weathering_failure(&granite_material(), 3000.0, 9.81, 1e-6);
/// assert!(t.is_some());
/// assert!(t.unwrap() > 0.0);
/// ```
#[must_use]
pub fn time_to_weathering_failure(
    material: &Material,
    depth_m: f64,
    gravity: f64,
    weathering_rate: f64,
) -> Option<f64> {
    if weathering_rate.is_nan() || weathering_rate <= 0.0 {
        return None;
    }
    if material.yield_strength.is_nan() || material.yield_strength <= 0.0 {
        return Some(0.0); // no strength to lose
    }
    let stress = material.density * gravity * depth_m;
    // Find w where yield_strength * (1 - 0.95w) = stress
    // w = (1 - stress/yield_strength) / 0.95
    let w_fail = (1.0 - stress / material.yield_strength) / 0.95;
    if w_fail.is_nan() {
        None
    } else if w_fail <= 0.0 {
        Some(0.0) // already failed
    } else if w_fail >= 1.0 {
        None // never fails
    } else {
        Some(w_fail / weathering_rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_6;

    // --- Seismic velocity tests ---

    #[test]
    fn granite_vp_realistic() {
        let mat = granite_material();
        let vp = p_wave_velocity(&mat);
        // Granite Vp typically 4500-6500 m/s depending on E
        assert!(
            vp > 4000.0 && vp < 7000.0,
            "Granite Vp should be ~4500-6500, got {vp}"
        );
    }

    #[test]
    fn granite_vs_realistic() {
        let mat = granite_material();
        let vs = s_wave_velocity(&mat);
        // Granite Vs typically 3000-3500 m/s
        assert!(
            vs > 2500.0 && vs < 4000.0,
            "Granite Vs should be ~3000-3500, got {vs}"
        );
    }

    #[test]
    fn vp_always_greater_than_vs() {
        for mat in [
            granite_material(),
            basalt_material(),
            limestone_material(),
            sandstone_material(),
            marble_material(),
            shale_material(),
            quartzite_material(),
            gneiss_material(),
        ] {
            let vp = p_wave_velocity(&mat);
            let vs = s_wave_velocity(&mat);
            assert!(vp > vs, "Vp should always exceed Vs for {}", mat.name);
        }
    }

    #[test]
    fn vp_vs_ratio_reasonable() {
        let mat = granite_material();
        let ratio = vp_vs_ratio(&mat);
        // For ν=0.25, Vp/Vs = √3 ≈ 1.732
        assert!(
            ratio > 1.5 && ratio < 2.5,
            "Vp/Vs should be ~1.7, got {ratio}"
        );
    }

    #[test]
    fn poisson_from_velocities_roundtrip() {
        let mat = granite_material();
        let vp = p_wave_velocity(&mat);
        let vs = s_wave_velocity(&mat);
        let nu = poisson_from_velocities(vp, vs).unwrap();
        assert!(
            (nu - mat.poisson_ratio).abs() < 0.01,
            "Recovered ν should match, got {nu}"
        );
    }

    // --- Mohr-Coulomb tests ---

    #[test]
    fn mohr_coulomb_strength_increases_with_pressure() {
        let phi = std::f64::consts::FRAC_PI_4 * 0.75; // ~34°
        let s1 = mohr_coulomb_strength(10e6, phi, 10e6);
        let s2 = mohr_coulomb_strength(10e6, phi, 50e6);
        assert!(s2 > s1);
    }

    #[test]
    fn mohr_coulomb_failure_at_high_shear() {
        let stress = StressTensor::new(100e6, 0.0, 0.0, 0.0, 0.0, 0.0); // uniaxial 100 MPa
        let failed = mohr_coulomb_failure(&stress, 10e6, FRAC_PI_6);
        assert!(failed, "Should fail under 100 MPa uniaxial stress");
    }

    #[test]
    fn mohr_coulomb_stable_at_low_stress() {
        let stress = StressTensor::new(1e6, 1e6, 1e6, 0.0, 0.0, 0.0); // 1 MPa hydrostatic
        let failed = mohr_coulomb_failure(&stress, 10e6, FRAC_PI_6);
        assert!(!failed, "Should be stable under 1 MPa hydrostatic");
    }

    #[test]
    fn mohr_coulomb_safety_factor_above_one_is_stable() {
        let stress = StressTensor::new(5e6, 5e6, 5e6, 0.0, 0.0, 0.0);
        let fos = mohr_coulomb_safety_factor(&stress, 10e6, FRAC_PI_6);
        assert!(fos > 1.0);
    }

    // --- Failure mode tests ---

    #[test]
    fn shallow_stress_is_brittle() {
        let mode = classify_failure_mode(
            5e6,   // low confining
            100e6, // high differential
            10e6,  // cohesion
            FRAC_PI_6, 150e6, // yield strength
        );
        assert_eq!(mode, FailureMode::Brittle);
    }

    #[test]
    fn deep_stress_is_ductile() {
        let mode = classify_failure_mode(
            500e6, // high confining
            200e6, // differential > yield
            10e6, FRAC_PI_6, 150e6,
        );
        assert_eq!(mode, FailureMode::Ductile);
    }

    #[test]
    fn low_stress_is_stable() {
        let mode = classify_failure_mode(
            50e6, // moderate confining
            10e6, // low differential
            10e6, FRAC_PI_6, 150e6,
        );
        assert_eq!(mode, FailureMode::Stable);
    }

    #[test]
    fn brittle_ductile_depth_positive() {
        let mat = granite_material();
        let depth = brittle_ductile_transition_depth(&mat, 10e6, FRAC_PI_6, 9.81);
        assert!(depth > 0.0);
        // For granite: ~(75e6 - 10e6) / (2700 * 9.81 * tan(30°)) ≈ 4.2 km
        assert!(
            depth > 1000.0 && depth < 10_000.0,
            "BDT depth should be ~4 km, got {depth}"
        );
    }

    // --- Slope stability tests ---

    #[test]
    fn flat_slope_infinite_safety() {
        let fos = infinite_slope_safety_factor(10e3, FRAC_PI_6, 26_500.0, 5.0, 0.0);
        assert_eq!(fos, f64::INFINITY);
    }

    #[test]
    fn steep_slope_lower_safety() {
        let gentle =
            infinite_slope_safety_factor(10e3, FRAC_PI_6, 26_500.0, 5.0, 15.0_f64.to_radians());
        let steep =
            infinite_slope_safety_factor(10e3, FRAC_PI_6, 26_500.0, 5.0, 45.0_f64.to_radians());
        assert!(gentle > steep);
    }

    #[test]
    fn cohesion_increases_safety() {
        let low_c =
            infinite_slope_safety_factor(5e3, FRAC_PI_6, 26_500.0, 5.0, 30.0_f64.to_radians());
        let high_c =
            infinite_slope_safety_factor(50e3, FRAC_PI_6, 26_500.0, 5.0, 30.0_f64.to_radians());
        assert!(high_c > low_c);
    }

    // --- Material preset tests ---

    #[test]
    fn quartzite_stiffest_rock() {
        let rocks = [
            granite_material(),
            basalt_material(),
            limestone_material(),
            sandstone_material(),
            marble_material(),
            shale_material(),
            quartzite_material(),
            gneiss_material(),
        ];
        let max_e = rocks
            .iter()
            .max_by(|a, b| a.youngs_modulus.partial_cmp(&b.youngs_modulus).unwrap())
            .unwrap();
        assert_eq!(max_e.name, "Quartzite");
    }

    #[test]
    fn all_presets_positive_density() {
        for mat in [
            granite_material(),
            basalt_material(),
            limestone_material(),
            sandstone_material(),
            marble_material(),
            shale_material(),
            quartzite_material(),
            gneiss_material(),
        ] {
            assert!(mat.density > 0.0, "{} density should be positive", mat.name);
        }
    }

    #[test]
    fn drucker_prager_conversion() {
        let (alpha, k) = mohr_coulomb_to_drucker_prager(FRAC_PI_6, 10e6);
        assert!(alpha > 0.0);
        assert!(k > 0.0);
    }

    // --- Seismic attenuation tests ---

    #[test]
    fn vp_decreases_with_temperature() {
        let mat = granite_material();
        let cold = p_wave_at_temperature(&mat, 20.0, 20.0);
        let hot = p_wave_at_temperature(&mat, 500.0, 20.0);
        assert!(hot < cold);
    }

    #[test]
    fn vs_decreases_with_temperature() {
        let mat = granite_material();
        let cold = s_wave_at_temperature(&mat, 20.0, 20.0);
        let hot = s_wave_at_temperature(&mat, 500.0, 20.0);
        assert!(hot < cold);
    }

    #[test]
    fn velocity_at_reference_temp_equals_base() {
        let mat = granite_material();
        let vp_base = p_wave_velocity(&mat);
        let vp_ref = p_wave_at_temperature(&mat, 20.0, 20.0);
        assert!((vp_base - vp_ref).abs() < 0.01);
    }

    #[test]
    fn velocity_depth_profile_monotonic_decrease() {
        let mat = granite_material();
        let profile = velocity_depth_profile(&mat, 15.0, 25.0, 30.0, 10);
        assert_eq!(profile.len(), 11);
        for pair in profile.windows(2) {
            assert!(pair[1].1 <= pair[0].1, "Vp should decrease with depth");
            assert!(pair[1].2 <= pair[0].2, "Vs should decrease with depth");
        }
    }

    // --- Weathering-mechanics feedback tests ---

    #[test]
    fn weathered_granite_weaker() {
        let fresh = granite_material();
        let degraded = weathered_material(&fresh, 0.5);
        assert!(degraded.youngs_modulus < fresh.youngs_modulus);
        assert!(degraded.yield_strength < fresh.yield_strength);
    }

    #[test]
    fn fully_weathered_very_weak() {
        let fresh = granite_material();
        let saprolite = weathered_material(&fresh, 1.0);
        assert!(saprolite.youngs_modulus < fresh.youngs_modulus * 0.15);
        assert!(saprolite.yield_strength < fresh.yield_strength * 0.10);
    }

    #[test]
    fn unweathered_unchanged() {
        let fresh = granite_material();
        let same = weathered_material(&fresh, 0.0);
        assert!((same.youngs_modulus - fresh.youngs_modulus).abs() < 1.0);
    }

    #[test]
    fn time_to_failure_finite_at_depth() {
        let mat = granite_material();
        let time = time_to_weathering_failure(&mat, 3000.0, 9.81, 1e-6);
        assert!(time.is_some());
        assert!(time.unwrap() > 0.0);
    }

    #[test]
    fn time_to_failure_none_for_shallow() {
        let mat = granite_material();
        // Shallow — stress much less than yield strength even at full weathering
        let time = time_to_weathering_failure(&mat, 100.0, 9.81, 1e-6);
        assert!(
            time.is_none(),
            "Very shallow rock should never fail under own weight"
        );
    }

    // --- 1.1.1 audit regressions ---

    #[test]
    fn mohr_coulomb_uses_dravya_tension_positive_convention() {
        // 1.1.0 read compression as negative normal stress: this confined,
        // low-shear state "failed" with FoS −5.16.
        let confined = StressTensor::new(-120e6, -100e6, -100e6, 0.0, 0.0, 0.0);
        assert!(!mohr_coulomb_failure(&confined, 10e6, FRAC_PI_6));
        let fos = mohr_coulomb_safety_factor(&confined, 10e6, FRAC_PI_6);
        assert!((fos - (10e6 * 0.75_f64.sqrt() + 110e6 * 0.5) / 10e6).abs() < 1e-9);
    }

    #[test]
    fn mohr_coulomb_tangent_criterion() {
        // σ = (120, 120, 20) MPa compression: τ_max = 50, σm = 70,
        // strength = 8.66 + 35 = 43.66 → FoS 0.873 (1.1.0 said 1.201, stable)
        let s = StressTensor::new(-120e6, -120e6, -20e6, 0.0, 0.0, 0.0);
        let fos = mohr_coulomb_safety_factor(&s, 10e6, FRAC_PI_6);
        assert!((fos - 0.873).abs() < 1e-3, "{fos}");
        assert!(mohr_coulomb_failure(&s, 10e6, FRAC_PI_6));
        // Uniaxial compression at exactly the UCS is on the envelope
        let ucs = 2.0 * 10e6 * FRAC_PI_6.cos() / (1.0 - FRAC_PI_6.sin());
        let at_ucs = StressTensor::new(-ucs, 0.0, 0.0, 0.0, 0.0, 0.0);
        assert!((mohr_coulomb_safety_factor(&at_ucs, 10e6, FRAC_PI_6) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn mohr_coulomb_failure_agrees_with_safety_factor() {
        for (s, c, fails) in [
            // hydrostatic tension past the apex: no strength left
            (
                StressTensor::new(50e6, 50e6, 50e6, 0.0, 0.0, 0.0),
                10e6,
                true,
            ),
            (
                StressTensor::new(50.001e6, 50e6, 50e6, 0.0, 0.0, 0.0),
                10e6,
                true,
            ),
            // unloaded, cohesionless: on the envelope, not failed
            (StressTensor::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0), 0.0, false),
            (
                StressTensor::new(-120e6, -100e6, -100e6, 0.0, 0.0, 0.0),
                10e6,
                false,
            ),
            (
                StressTensor::new(-100e6, 0.0, 0.0, 0.0, 0.0, 0.0),
                10e6,
                true,
            ),
        ] {
            let fos = mohr_coulomb_safety_factor(&s, c, FRAC_PI_6);
            assert_eq!(mohr_coulomb_failure(&s, c, FRAC_PI_6), fails, "{s:?}");
            assert_eq!(fos < 1.0, fails, "{s:?}: FoS {fos}");
            assert!(fos >= 0.0);
        }
    }

    #[test]
    fn failure_mode_thresholds() {
        // Δσ_f at σ3 = 50 MPa is 134.6 MPa (1.1.0 used 77.7)
        let df = mohr_coulomb_differential_strength(50e6, 10e6, FRAC_PI_6);
        assert!((df - 134.64e6).abs() < 0.1e6, "{df}");
        assert_eq!(
            classify_failure_mode(50e6, 100e6, 10e6, FRAC_PI_6, 150e6),
            FailureMode::Stable
        );
        assert_eq!(
            classify_failure_mode(50e6, 140e6, 10e6, FRAC_PI_6, 150e6),
            FailureMode::Brittle
        );
        assert_eq!(
            classify_failure_mode(0.0, 200e6, 10e6, FRAC_PI_6, 150e6),
            FailureMode::Brittle
        );
        assert_eq!(
            classify_failure_mode(100e6, 160e6, 10e6, FRAC_PI_6, 150e6),
            FailureMode::Ductile
        );
        assert_eq!(
            classify_failure_mode(f64::NAN, 1e9, 10e6, FRAC_PI_6, 150e6),
            FailureMode::Stable
        );
    }

    #[test]
    fn transition_depth_consistent_with_failure_mode() {
        let mat = granite_material();
        let z = brittle_ductile_transition_depth(&mat, 10e6, FRAC_PI_6, 9.81);
        let sigma3 = |z: f64| mat.density * 9.81 * z;
        let df = |z: f64| mohr_coulomb_differential_strength(sigma3(z), 10e6, FRAC_PI_6);
        assert!((df(z) - mat.yield_strength).abs() < 1.0);
        assert_eq!(
            brittle_ductile_transition_depth(&mat, 10e6, 0.0, 9.81),
            f64::INFINITY
        );
        assert_eq!(
            brittle_ductile_transition_depth(&mat, 10e6, FRAC_PI_6, 0.0),
            f64::INFINITY
        );
        assert_eq!(
            brittle_ductile_transition_depth(&mat, 500e6, FRAC_PI_6, 9.81),
            0.0
        );
    }

    #[test]
    fn velocity_temperature_coefficients() {
        let mat = granite_material();
        let vp0 = p_wave_velocity(&mat);
        let vp = p_wave_at_temperature(&mat, 520.0, 20.0);
        assert!((vp / vp0 - (1.0 - 500.0 * 6.5e-5)).abs() < 1e-12);
        assert!(p_wave_at_temperature(&mat, f64::NAN, 20.0).is_nan());
        assert!(s_wave_at_temperature(&mat, f64::NAN, 20.0).is_nan());
    }

    #[test]
    fn profile_steps_guards() {
        let mat = granite_material();
        let p = velocity_depth_profile(&mat, 15.0, 25.0, 30.0, 0);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].0, 0.0);
        let p = velocity_depth_profile(&mat, 15.0, 25.0, 30.0, usize::MAX);
        assert_eq!(p.len(), MAX_PROFILE_STEPS + 1);
    }

    #[test]
    fn weathered_poisson_stays_below_half() {
        let mut soft = granite_material();
        soft.poisson_ratio = 0.4;
        let w = weathered_material(&soft, 1.0);
        assert!(w.poisson_ratio < 0.5);
        assert!(p_wave_velocity(&w).is_finite());
    }

    #[test]
    fn weathering_failure_degenerate_inputs() {
        let mut mat = granite_material();
        assert!(time_to_weathering_failure(&mat, 100.0, 9.81, f64::NAN).is_none());
        mat.yield_strength = 0.0;
        assert_eq!(time_to_weathering_failure(&mat, 0.0, 9.81, 1e-6), Some(0.0));
    }

    #[test]
    fn cohesionless_slope_at_zero_depth() {
        let fos = infinite_slope_safety_factor(0.0, FRAC_PI_6, 20e3, 0.0, 0.4);
        assert!((fos - FRAC_PI_6.tan() / 0.4_f64.tan()).abs() < 1e-12);
    }

    #[test]
    fn failure_mode_serde_roundtrip() {
        for m in [
            FailureMode::Brittle,
            FailureMode::Ductile,
            FailureMode::Stable,
        ] {
            let back: FailureMode =
                serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
            assert_eq!(m, back);
        }
    }
}
