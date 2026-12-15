//! Hydrology — groundwater flow, sediment transport, and surface water modeling
//! powered by the pravash fluid dynamics crate.
//!
//! Requires the `fluids` feature.

use pravash::buoyancy;
use pravash::{FluidConfig, FluidParticle};

/// Fluid presets for geological contexts.
///
/// # Examples
///
/// ```
/// # use khanij::hydrology::fluids;
/// let gw = fluids::GROUNDWATER;
/// assert!((gw.density - 1000.0).abs() < 1.0);
///
/// let lava = fluids::LAVA;
/// assert!(lava.density > 2500.0);
/// ```
pub mod fluids {
    use pravash::FluidMaterial;

    /// Fresh water at 20 °C (pravash `FluidMaterial::WATER`, μ = 1.0 mPa·s;
    /// at 15 °C groundwater μ ≈ 1.14 mPa·s).
    pub const GROUNDWATER: FluidMaterial = FluidMaterial::WATER;

    /// Basaltic lava (~1100°C). High density, very high viscosity.
    pub const LAVA: FluidMaterial = FluidMaterial::LAVA;

    /// Create a brine fluid (saline groundwater).
    /// - `salinity_fraction`: salt mass fraction (0.0-0.35)
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::hydrology::fluids;
    /// let seawater = fluids::brine(0.035).unwrap();
    /// assert!(seawater.density > 1000.0);
    /// ```
    #[must_use]
    pub fn brine(salinity_fraction: f64) -> Option<FluidMaterial> {
        if !(0.0..=0.35).contains(&salinity_fraction) {
            return None;
        }
        // Density increases ~0.7 kg/m³ per 1‰ salinity
        let density = 1000.0 + 700.0 * salinity_fraction;
        // Viscosity increases slightly with salinity
        let viscosity = 0.001 * (1.0 + 1.5 * salinity_fraction);
        FluidMaterial::custom(density, viscosity, 0.073, 1500.0).ok()
    }

    /// Random close packing fraction of spheres, φ_m in Krieger–Dougherty.
    const MAX_PACKING: f64 = 0.64;

    /// Create a sediment-laden flow (turbidity current / debris flow).
    /// - `sediment_fraction`: volume fraction of suspended sediment (0.0-0.6)
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::hydrology::fluids;
    /// let laden = fluids::sediment_laden(0.3).unwrap();
    /// assert!(laden.density > 1400.0);
    /// ```
    #[must_use]
    pub fn sediment_laden(sediment_fraction: f64) -> Option<FluidMaterial> {
        if !(0.0..=0.6).contains(&sediment_fraction) {
            return None;
        }
        // Mixture density: water + sediment (quartz ~2650 kg/m³)
        let density = 1000.0 * (1.0 - sediment_fraction) + 2650.0 * sediment_fraction;
        // Krieger–Dougherty: μ_eff = μ(1 − φ/φ_m)^(−[η]φ_m), [η] = 2.5 and
        // random close packing φ_m = 0.64. Reduces to Einstein's 1 + 2.5φ
        // when dilute, and rises steeply towards debris-flow concentrations
        // (2.75× at φ = 0.3, ~84× at φ = 0.6).
        let viscosity = 0.001 * (1.0 - sediment_fraction / MAX_PACKING).powf(-2.5 * MAX_PACKING);
        FluidMaterial::custom(density, viscosity, 0.073, 1500.0).ok()
    }
}

/// Terminal settling velocity of a sediment grain using Stokes' law
/// (valid for Re < 1, i.e., quartz grains finer than ~0.1 mm in water; for
/// coarser grains it overestimates — 0.5 mm gives 0.22 m/s against a
/// measured ~0.07 m/s).
///
/// - `grain_density`: density of grain in kg/m³ (quartz: 2650)
/// - `fluid_density`: density of fluid in kg/m³ (water: 1000)
/// - `grain_diameter_m`: grain diameter in metres
/// - `fluid_viscosity`: dynamic viscosity in Pa·s (water: 0.001)
/// - `gravity`: gravitational acceleration (9.81 m/s²)
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// // 20 µm silt: v ≈ 0.36 mm/s, grain Reynolds number ≈ 0.007
/// let v = stokes_settling_velocity(2650.0, 1000.0, 2e-5, 0.001, 9.81);
/// assert!((v - 3.6e-4).abs() < 1e-5);
/// ```
#[must_use]
pub fn stokes_settling_velocity(
    grain_density: f64,
    fluid_density: f64,
    grain_diameter_m: f64,
    fluid_viscosity: f64,
    gravity: f64,
) -> f64 {
    let delta_rho = grain_density - fluid_density;
    (delta_rho * gravity * grain_diameter_m.powi(2)) / (18.0 * fluid_viscosity)
}

/// Reynolds number for flow around a sediment grain.
/// Determines whether Stokes' law is valid (Re < 1).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let re = grain_reynolds_number(1000.0, 0.01, 0.001, 0.001).unwrap();
/// assert!(re > 0.0);
/// ```
#[must_use]
pub fn grain_reynolds_number(
    fluid_density: f64,
    velocity: f64,
    grain_diameter_m: f64,
    fluid_viscosity: f64,
) -> Option<f64> {
    buoyancy::reynolds_number(fluid_density, velocity, grain_diameter_m, fluid_viscosity).ok()
}

/// Flow regime classification for sediment transport.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// // Slow groundwater flow is laminar
/// let regime = flow_regime(1000.0, 0.0001, 0.01, 0.001);
/// assert!(regime.is_some());
/// ```
#[must_use]
pub fn flow_regime(
    fluid_density: f64,
    velocity: f64,
    channel_depth_m: f64,
    fluid_viscosity: f64,
) -> Option<buoyancy::FlowRegime> {
    let re = buoyancy::reynolds_number(fluid_density, velocity, channel_depth_m, fluid_viscosity)
        .ok()?;
    if re < 500.0 {
        Some(buoyancy::FlowRegime::Laminar)
    } else if re < 2000.0 {
        Some(buoyancy::FlowRegime::Transitional)
    } else {
        Some(buoyancy::FlowRegime::Turbulent)
    }
}

/// Buoyancy force on a submerged rock or mineral grain.
///
/// - `fluid_density`: kg/m³
/// - `gravity`: m/s²
/// - `displaced_volume`: m³
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let fb = buoyancy_force(1000.0, 9.81, 1.0);
/// assert!((fb - 9810.0).abs() < 1.0);
/// ```
#[must_use]
pub fn buoyancy_force(fluid_density: f64, gravity: f64, displaced_volume: f64) -> f64 {
    buoyancy::buoyancy_force(fluid_density, gravity, displaced_volume)
}

/// Drag force on a sediment grain moving through fluid.
///
/// - `fluid_density`: kg/m³
/// - `velocity`: m/s
/// - `drag_coefficient`: dimensionless (sphere ≈ 0.47)
/// - `cross_section_area`: m²
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let fd = sediment_drag_force(1000.0, 1.0, 0.47, 0.01);
/// assert!(fd > 0.0);
/// ```
#[must_use]
pub fn sediment_drag_force(
    fluid_density: f64,
    velocity: f64,
    drag_coefficient: f64,
    cross_section_area: f64,
) -> f64 {
    buoyancy::drag_force(
        fluid_density,
        velocity,
        drag_coefficient,
        cross_section_area,
    )
}

/// Terminal velocity of a falling rock or grain using pravash:
/// v_t = √(2·m·g / (ρ_f·C_d·A)).
///
/// The formula has no buoyancy term. For a grain in water pass its buoyant
/// mass m·(1 − ρ_f/ρ_s) — otherwise quartz in water comes out
/// √(2650/1650) = 1.27× too fast; in air the difference is negligible.
///
/// - `mass`: kg
/// - `gravity`: m/s²
/// - `fluid_density`: kg/m³
/// - `drag_coefficient`: dimensionless
/// - `area`: cross-sectional area in m²
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let vt = terminal_velocity(0.01, 9.81, 1000.0, 0.47, 0.001).unwrap();
/// assert!(vt > 0.0);
/// ```
#[must_use]
pub fn terminal_velocity(
    mass: f64,
    gravity: f64,
    fluid_density: f64,
    drag_coefficient: f64,
    area: f64,
) -> Option<f64> {
    buoyancy::terminal_velocity(mass, gravity, fluid_density, drag_coefficient, area).ok()
}

/// Darcy's law for groundwater flow through porous rock.
///
/// - `hydraulic_conductivity`: K in m/s (depends on rock type)
/// - `hydraulic_gradient`: dimensionless (Δh/Δl)
/// - `area`: cross-sectional area in m²
///
/// Returns volumetric flow rate in m³/s.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// # use khanij::hydrology::conductivity;
/// let q = darcy_flow(conductivity::SANDSTONE, 0.01, 100.0);
/// assert!((q - 1e-6).abs() < 1e-10);
/// ```
#[must_use]
pub fn darcy_flow(hydraulic_conductivity: f64, hydraulic_gradient: f64, area: f64) -> f64 {
    hydraulic_conductivity * hydraulic_gradient * area
}

/// Aquifer storage coefficient (storativity) — dimensionless.
/// Fraction of water released per unit area per unit decline in head.
///
/// # Examples
///
/// ```
/// # use khanij::hydrology::storativity;
/// assert!(storativity::UNCONFINED_SAND > storativity::CONFINED_TYPICAL);
/// ```
pub mod storativity {
    /// Confined aquifer (typical range 1e-5 to 1e-3).
    pub const CONFINED_TYPICAL: f64 = 1e-4;
    /// Unconfined aquifer (specific yield, typically 0.01 to 0.30).
    pub const UNCONFINED_SAND: f64 = 0.25;
    pub const UNCONFINED_GRAVEL: f64 = 0.22;
    pub const UNCONFINED_SILT: f64 = 0.08;
    pub const UNCONFINED_CLAY: f64 = 0.03;
}

/// Theis well function W(u) — the exponential integral E₁(u).
///
/// W(u) = ∫_u^∞ (e⁻ᵗ / t) dt
///
/// Valid for u > 0. Used in the Theis equation for transient well drawdown.
/// Computed via hisab Gauss-Legendre quadrature.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let w = well_function(0.01);
/// assert!(w > well_function(0.1));
/// ```
#[must_use]
pub fn well_function(u: f64) -> f64 {
    use hisab::calc;
    if u.is_nan() {
        return f64::NAN; // `.max(0.0)` below would turn it into 0
    }
    if u <= 0.0 {
        return f64::INFINITY;
    }
    // Substitution t = e^s transforms ∫_u^∞ e^(-t)/t dt into ∫_{ln(u)}^∞ e^{-e^s} ds,
    // which is smooth and well-behaved for numerical integration.
    let s_lo = u.ln();
    let s_hi = (u + 40.0).ln(); // e^(-40) ≈ 4e-18, tail is negligible
    calc::integral_gauss_legendre(|s| (-s.exp()).exp(), s_lo, s_hi, 200)
        .unwrap_or(0.0)
        .max(0.0)
}

/// Theis equation: drawdown at distance `r` from a pumping well at time `t`.
///
/// s(r,t) = Q / (4π·T) · W(u)  where  u = r²·S / (4·T·t)
///
/// - `pumping_rate`: Q in m³/s
/// - `transmissivity`: T = K·b in m²/s (hydraulic conductivity × aquifer thickness)
/// - `storativity`: S (dimensionless)
/// - `distance_m`: r, distance from well in metres
/// - `time_seconds`: t, time since pumping began
///
/// Returns drawdown in metres: 0 before pumping starts (t ≤ 0) or for
/// Q = 0, ±∞ at the well axis (r = 0; negative for injection), and NaN for
/// non-positive transmissivity or storativity, negative distance, or any
/// NaN input.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let s = theis_drawdown(0.01, 0.001, 1e-4, 10.0, 86400.0);
/// assert!(s > 0.0);
/// assert!(theis_drawdown(0.01, -0.001, 1e-4, 10.0, 86400.0).is_nan());
/// ```
#[must_use]
pub fn theis_drawdown(
    pumping_rate: f64,
    transmissivity: f64,
    storativity: f64,
    distance_m: f64,
    time_seconds: f64,
) -> f64 {
    if let Some(early) = drawdown_guard(
        pumping_rate,
        transmissivity,
        storativity,
        distance_m,
        time_seconds,
    ) {
        return early;
    }
    let u = distance_m.powi(2) * storativity / (4.0 * transmissivity * time_seconds);
    let w = well_function(u);
    pumping_rate / (4.0 * std::f64::consts::PI * transmissivity) * w
}

/// Cooper-Jacob approximation of drawdown (valid for small u, i.e., long time
/// or small distance).
///
/// s ≈ Q / (4π·T) · [ln(2.25·T·t / (r²·S))]
///
/// Same parameters and invalid-input results as `theis_drawdown`; returns 0
/// beyond the radius of influence, where the approximation's logarithm
/// turns negative.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let cj = cooper_jacob_drawdown(0.01, 0.001, 1e-4, 10.0, 864_000.0);
/// assert!(cj > 0.0);
/// ```
#[must_use]
pub fn cooper_jacob_drawdown(
    pumping_rate: f64,
    transmissivity: f64,
    storativity: f64,
    distance_m: f64,
    time_seconds: f64,
) -> f64 {
    if let Some(early) = drawdown_guard(
        pumping_rate,
        transmissivity,
        storativity,
        distance_m,
        time_seconds,
    ) {
        return early;
    }
    let arg = 2.25 * transmissivity * time_seconds / (distance_m.powi(2) * storativity);
    if arg <= 1.0 {
        return 0.0; // approximation not valid
    }
    pumping_rate / (4.0 * std::f64::consts::PI * transmissivity) * arg.ln()
}

/// Shared input handling for the drawdown functions: `Some(result)` when it
/// is decided without the formula (NaN for invalid input, 0 before pumping,
/// ∞ at the well axis).
fn drawdown_guard(
    pumping_rate: f64,
    transmissivity: f64,
    storativity: f64,
    distance_m: f64,
    time_seconds: f64,
) -> Option<f64> {
    if [
        pumping_rate,
        transmissivity,
        storativity,
        distance_m,
        time_seconds,
    ]
    .iter()
    .any(|x| x.is_nan())
        || transmissivity <= 0.0
        || storativity <= 0.0
        || distance_m < 0.0
    {
        return Some(f64::NAN);
    }
    if time_seconds <= 0.0 || pumping_rate == 0.0 {
        return Some(0.0);
    }
    if distance_m == 0.0 {
        // ±∞: drawdown for pumping, mounding (negative) for injection
        return Some(f64::INFINITY.copysign(pumping_rate));
    }
    None
}

/// Radius of influence of a pumping well (where drawdown ≈ 0).
///
/// R = √(2.25 · T · t / S)
///
/// - `transmissivity`: T in m²/s
/// - `storativity`: S (dimensionless)
/// - `time_seconds`: time since pumping began
///
/// Returns radius in metres (Cooper-Jacob r₀): 0 for t ≤ 0, NaN for
/// non-positive transmissivity or storativity.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let r = radius_of_influence(0.001, 1e-4, 86400.0);
/// assert!(r > 0.0);
/// assert!(radius_of_influence(0.001, 0.0, 86400.0).is_nan());
/// ```
#[must_use]
pub fn radius_of_influence(transmissivity: f64, storativity: f64, time_seconds: f64) -> f64 {
    if !(transmissivity > 0.0 && storativity > 0.0) || time_seconds.is_nan() {
        return f64::NAN;
    }
    if time_seconds <= 0.0 {
        return 0.0;
    }
    (2.25 * transmissivity * time_seconds / storativity).sqrt()
}

/// Hydraulic conductivity values for common rock types in m/s.
///
/// # Examples
///
/// ```
/// # use khanij::hydrology::conductivity;
/// assert!(conductivity::GRAVEL > conductivity::CLAY);
/// ```
pub mod conductivity {
    pub const GRAVEL: f64 = 1e-2;
    pub const COARSE_SAND: f64 = 1e-3;
    pub const FINE_SAND: f64 = 1e-5;
    pub const SILT: f64 = 1e-7;
    pub const CLAY: f64 = 1e-9;
    pub const SANDSTONE: f64 = 1e-6;
    pub const FRACTURED_GRANITE: f64 = 1e-6;
    pub const UNFRACTURED_GRANITE: f64 = 1e-12;
    pub const LIMESTONE_KARST: f64 = 1e-2;
    pub const LIMESTONE_INTACT: f64 = 1e-8;
}

/// Create a pravash `FluidConfig` for a 2D surface water simulation domain.
///
/// - `width`: domain width in metres
/// - `height`: domain height in metres
/// - `smoothing_radius`: SPH kernel radius (typical: 0.1-1.0 m)
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let config = surface_water_config(100.0, 50.0, 0.5);
/// assert!((config.rest_density - 1000.0).abs() < 1.0);
/// ```
#[must_use]
pub fn surface_water_config(width: f64, height: f64, smoothing_radius: f64) -> FluidConfig {
    use hisab::DVec3;
    let mut config = FluidConfig::water_2d();
    config.smoothing_radius = smoothing_radius;
    config.bounds_max = DVec3::new(width, height, 0.0);
    config
}

/// Create a water particle at the given 2D position for SPH simulation.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let p = water_particle(5.0, 3.0);
/// assert!((p.position.x - 5.0).abs() < f64::EPSILON);
/// ```
#[must_use]
pub fn water_particle(x: f64, y: f64) -> FluidParticle {
    FluidParticle::new_2d(x, y, 1.0)
}

/// Sediment transport regime based on the Hjulström curve.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let regime = transport_regime(0.001, 0.5);
/// assert_eq!(regime, TransportRegime::Erosion);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransportRegime {
    /// Velocity too low — sediment deposits on the bed.
    Deposition,
    /// Velocity sufficient to keep sediment in transport but not erode new grains.
    Transport,
    /// Velocity high enough to erode (entrain) grains from the bed.
    Erosion,
}

/// Grain size (m) at the minimum of the erosion curve in
/// [`hjulstrom_erosion_velocity`].
const HJULSTROM_MIN_D: f64 = 4e-4;

/// Hjulström curve: critical erosion velocity for a given grain diameter.
///
/// Returns the approximate mean flow velocity (m/s, about 1 m above the bed)
/// needed to erode a grain from the bed. The curve is U-shaped: fine
/// cohesive clays need high velocity, medium sand (~0.4 mm) the least,
/// coarse gravel high velocity again. A continuous two-branch fit:
///
/// - d ≥ 0.4 mm: v = 10·√d (grain weight; 0.2 m/s at 0.4 mm, 1 m/s at
///   10 mm, 3.2 m/s at 100 mm)
/// - d < 0.4 mm: v = 0.2·(0.4 mm / d)^0.4 (cohesion; 0.87 m/s at 10 µm),
///   evaluated at 1 µm for anything finer (2.2 m/s)
///
/// The empirical curve is a broad band (Hjulström 1935; Sundborg 1956), so
/// treat values as ±50 %. NaN or negative diameters give NaN.
///
/// - `grain_diameter_m`: grain diameter in metres
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let sand = hjulstrom_erosion_velocity(0.0005);
/// let clay = hjulstrom_erosion_velocity(0.00001);
/// assert!(sand < clay);
/// assert!((hjulstrom_erosion_velocity(0.01) - 1.0).abs() < 1e-12);
/// ```
#[must_use]
pub fn hjulstrom_erosion_velocity(grain_diameter_m: f64) -> f64 {
    if grain_diameter_m.is_nan() || grain_diameter_m < 0.0 {
        return f64::NAN;
    }
    let d = grain_diameter_m.max(1e-6);
    if d >= HJULSTROM_MIN_D {
        10.0 * d.sqrt()
    } else {
        10.0 * HJULSTROM_MIN_D.sqrt() * (HJULSTROM_MIN_D / d).powf(0.4)
    }
}

/// Hjulström curve: critical deposition (settling) velocity.
///
/// Below this velocity, grains settle out of suspension. Uses the settling
/// velocity of natural quartz grains in 20 °C water from Ferguson & Church
/// (2004), which follows the lower Hjulström curve:
///
/// w = R·g·d² / (18ν + √(0.75·R·g·d³)), R = 1.65, ν = 10⁻⁶ m²/s
///
/// (7.5 mm/s at 0.1 mm, 0.126 m/s at 1 mm; Stokes' law for fine grains,
/// a constant drag coefficient for gravel). NaN or negative diameters give
/// NaN.
///
/// - `grain_diameter_m`: grain diameter in metres
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let fine = hjulstrom_deposition_velocity(0.0001);
/// let coarse = hjulstrom_deposition_velocity(0.001);
/// assert!(coarse > fine);
/// assert!((coarse - 0.126).abs() < 0.001);
/// ```
#[must_use]
pub fn hjulstrom_deposition_velocity(grain_diameter_m: f64) -> f64 {
    const R: f64 = 1.65; // submerged specific gravity of quartz
    const G: f64 = 9.81;
    const NU: f64 = 1.0e-6; // water at 20 °C, m²/s
    let d = grain_diameter_m;
    if d.is_nan() || d < 0.0 {
        return f64::NAN;
    }
    R * G * d * d / (18.0 * NU + (0.75 * R * G * d * d * d).sqrt())
}

/// Classify the sediment transport regime for a given grain size and flow velocity.
///
/// NaN inputs give `Deposition`.
///
/// - `grain_diameter_m`: grain diameter in metres
/// - `flow_velocity`: water velocity in m/s
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(transport_regime(0.001, 0.001), TransportRegime::Deposition);
/// ```
#[must_use]
pub fn transport_regime(grain_diameter_m: f64, flow_velocity: f64) -> TransportRegime {
    let v_erosion = hjulstrom_erosion_velocity(grain_diameter_m);
    let v_deposition = hjulstrom_deposition_velocity(grain_diameter_m);

    if flow_velocity >= v_erosion {
        TransportRegime::Erosion
    } else if flow_velocity >= v_deposition {
        TransportRegime::Transport
    } else {
        TransportRegime::Deposition
    }
}

/// Shields parameter for incipient motion of a sediment grain.
///
/// θ = τ / ((ρ_s - ρ_f) · g · d)
///
/// Returns NaN when the grain is not denser than the fluid or the diameter
/// is not positive (the parameter is undefined there).
///
/// - `shear_stress`: bed shear stress in Pa
/// - `grain_density`: grain density in kg/m³ (quartz: 2650)
/// - `fluid_density`: fluid density in kg/m³ (water: 1000)
/// - `grain_diameter_m`: grain diameter in metres
/// - `gravity`: gravitational acceleration (9.81 m/s²)
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let theta = shields_parameter(5.0, 2650.0, 1000.0, 0.001, 9.81);
/// assert!(theta > SHIELDS_CRITICAL);
/// ```
#[must_use]
pub fn shields_parameter(
    shear_stress: f64,
    grain_density: f64,
    fluid_density: f64,
    grain_diameter_m: f64,
    gravity: f64,
) -> f64 {
    if !(grain_density > fluid_density && grain_diameter_m > 0.0) {
        return f64::NAN;
    }
    shear_stress / ((grain_density - fluid_density) * gravity * grain_diameter_m)
}

/// Critical Shields parameter for incipient motion, Soulsby & Whitehouse
/// (1997):
///
/// θ_cr = 0.30 / (1 + 1.2·D*) + 0.055·(1 − e^(−0.020·D*)),
/// D* = d·[g·(s − 1)/ν²]^(1/3)
///
/// It falls from ~0.1 for silt to a minimum of ~0.03 for medium–coarse sand
/// and tends to 0.055 for gravel ([`SHIELDS_CRITICAL`] is a single
/// coarse-sand value).
///
/// - `grain_diameter_m`: grain diameter in metres
/// - `grain_density`, `fluid_density`: kg/m³
/// - `kinematic_viscosity`: ν in m²/s (water at 20 °C: 1.0e-6)
/// - `gravity`: m/s²
///
/// Returns NaN for a grain no denser than the fluid or non-positive
/// diameter or viscosity.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let medium_sand = critical_shields_parameter(5e-4, 2650.0, 1000.0, 1e-6, 9.81);
/// assert!((medium_sand - 0.031).abs() < 0.001);
/// let silt = critical_shields_parameter(6.25e-5, 2650.0, 1000.0, 1e-6, 9.81);
/// assert!(silt > 0.1);
/// ```
#[must_use]
pub fn critical_shields_parameter(
    grain_diameter_m: f64,
    grain_density: f64,
    fluid_density: f64,
    kinematic_viscosity: f64,
    gravity: f64,
) -> f64 {
    if !(grain_density > fluid_density && grain_diameter_m > 0.0 && kinematic_viscosity > 0.0) {
        return f64::NAN;
    }
    let s = grain_density / fluid_density;
    let d_star = grain_diameter_m
        * (gravity * (s - 1.0) / (kinematic_viscosity * kinematic_viscosity)).cbrt();
    0.30 / (1.0 + 1.2 * d_star) + 0.055 * (1.0 - (-0.020 * d_star).exp())
}

/// A single critical Shields value, 0.047 (Meyer-Peter & Müller), suitable
/// for coarse sand to gravel in turbulent flow. For grain-size dependent
/// thresholds use [`critical_shields_parameter`].
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert!((SHIELDS_CRITICAL - 0.047).abs() < 1e-10);
/// ```
pub const SHIELDS_CRITICAL: f64 = 0.047;

/// Check if a grain will be mobilised: Shields parameter above the
/// Soulsby–Whitehouse critical value ([`critical_shields_parameter`]) for
/// the grain in water (dynamic viscosity 1.0 mPa·s at the given fluid
/// density). Grains no denser than the fluid return `false`.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert!(is_grain_mobile(5.0, 2650.0, 1000.0, 0.001, 9.81));
/// assert!(!is_grain_mobile(0.01, 2650.0, 1000.0, 0.01, 9.81));
/// ```
#[must_use]
pub fn is_grain_mobile(
    shear_stress: f64,
    grain_density: f64,
    fluid_density: f64,
    grain_diameter_m: f64,
    gravity: f64,
) -> bool {
    let nu = WATER_DYNAMIC_VISCOSITY / fluid_density;
    shields_parameter(
        shear_stress,
        grain_density,
        fluid_density,
        grain_diameter_m,
        gravity,
    ) > critical_shields_parameter(grain_diameter_m, grain_density, fluid_density, nu, gravity)
}

/// Dynamic viscosity of water at 20 °C (Pa·s), used by [`is_grain_mobile`].
const WATER_DYNAMIC_VISCOSITY: f64 = 1.0e-3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stokes_settling_sand_grain() {
        // Medium sand grain: 0.5mm diameter, quartz density
        let v = stokes_settling_velocity(2650.0, 1000.0, 0.0005, 0.001, 9.81);
        assert!(v > 0.0, "sand grain should settle");
        // Stokes gives ~0.22 m/s for 0.5mm (it overestimates outside Re < 1;
        // Ferguson & Church give ~0.07 m/s)
        assert!(v > 0.1 && v < 1.0);
        assert!(hjulstrom_deposition_velocity(0.0005) < v / 2.0);
    }

    #[test]
    fn clay_settles_slower_than_sand() {
        let sand = stokes_settling_velocity(2650.0, 1000.0, 0.001, 0.001, 9.81);
        let clay = stokes_settling_velocity(2650.0, 1000.0, 0.00001, 0.001, 9.81);
        assert!(sand > clay);
    }

    #[test]
    fn darcy_flow_through_sandstone() {
        let q = darcy_flow(conductivity::SANDSTONE, 0.01, 100.0);
        assert!(q > 0.0);
        // K=1e-6, i=0.01, A=100 → Q=1e-6 m³/s
        assert!((q - 1e-6).abs() < 1e-10);
    }

    #[test]
    fn unfractured_granite_nearly_impermeable() {
        let q_granite = darcy_flow(conductivity::UNFRACTURED_GRANITE, 0.01, 100.0);
        let q_gravel = darcy_flow(conductivity::GRAVEL, 0.01, 100.0);
        assert!(q_gravel > q_granite * 1e6);
    }

    #[test]
    fn brine_denser_than_freshwater() {
        let brine = fluids::brine(0.035).unwrap(); // seawater salinity
        assert!(brine.density > 1000.0);
    }

    #[test]
    fn sediment_laden_flow_denser() {
        let clear = fluids::GROUNDWATER;
        let laden = fluids::sediment_laden(0.3).unwrap();
        assert!(laden.density > clear.density);
    }

    #[test]
    fn buoyancy_on_submerged_rock() {
        // 1 m³ of rock submerged in water
        let fb = buoyancy_force(1000.0, 9.81, 1.0);
        assert!((fb - 9810.0).abs() < 1.0);
    }

    #[test]
    fn surface_water_config_valid() {
        let config = surface_water_config(100.0, 50.0, 0.5);
        assert!((config.rest_density - 1000.0).abs() < f64::EPSILON);
    }

    #[test]
    fn flow_regime_classification() {
        // Slow groundwater → laminar
        let regime = flow_regime(1000.0, 0.0001, 0.01, 0.001);
        assert_eq!(regime, Some(buoyancy::FlowRegime::Laminar));
    }

    #[test]
    fn grain_reynolds_small_for_clay() {
        let v = stokes_settling_velocity(2650.0, 1000.0, 0.00001, 0.001, 9.81);
        let re = grain_reynolds_number(1000.0, v, 0.00001, 0.001).unwrap();
        assert!(
            re < 1.0,
            "Clay grain Re should be <1 for Stokes validity, got {re}"
        );
    }

    // --- Hjulström curve tests ---

    #[test]
    fn hjulstrom_sand_easiest_to_erode() {
        // Medium sand (~0.5mm) should require less velocity than clay or gravel
        let sand = hjulstrom_erosion_velocity(0.0005);
        let clay = hjulstrom_erosion_velocity(0.00001);
        let gravel = hjulstrom_erosion_velocity(0.01);
        assert!(sand < clay, "Sand should erode easier than clay");
        assert!(sand < gravel, "Sand should erode easier than gravel");
    }

    #[test]
    fn hjulstrom_deposition_increases_with_size() {
        let fine = hjulstrom_deposition_velocity(0.0001);
        let coarse = hjulstrom_deposition_velocity(0.001);
        assert!(coarse > fine);
    }

    #[test]
    fn transport_regime_classification() {
        let d = 0.001; // 1mm sand
        let v_erosion = hjulstrom_erosion_velocity(d);
        let v_deposition = hjulstrom_deposition_velocity(d);

        assert_eq!(
            transport_regime(d, v_erosion + 0.1),
            TransportRegime::Erosion
        );
        // Midpoint between deposition and erosion velocity → transport
        let v_transport = (v_deposition + v_erosion) / 2.0;
        assert_eq!(transport_regime(d, v_transport), TransportRegime::Transport);
        assert_eq!(
            transport_regime(d, v_deposition * 0.5),
            TransportRegime::Deposition
        );
    }

    #[test]
    fn shields_mobile_at_high_stress() {
        // High shear stress should mobilise sand
        assert!(is_grain_mobile(5.0, 2650.0, 1000.0, 0.001, 9.81));
    }

    #[test]
    fn shields_immobile_at_low_stress() {
        // Very low shear stress should not mobilise gravel
        assert!(!is_grain_mobile(0.01, 2650.0, 1000.0, 0.01, 9.81));
    }

    // --- Groundwater tests ---

    #[test]
    fn theis_drawdown_near_well() {
        // Pumping 0.01 m³/s from confined aquifer (T=0.001, S=1e-4)
        // At 10m after 1 day (86400s)
        let s = theis_drawdown(0.01, 0.001, 1e-4, 10.0, 86400.0);
        assert!(s > 0.0, "Should have measurable drawdown near well");
    }

    #[test]
    fn theis_drawdown_decreases_with_distance() {
        let near = theis_drawdown(0.01, 0.001, 1e-4, 10.0, 86400.0);
        let far = theis_drawdown(0.01, 0.001, 1e-4, 100.0, 86400.0);
        assert!(near > far);
    }

    #[test]
    fn theis_drawdown_increases_with_time() {
        let early = theis_drawdown(0.01, 0.001, 1e-4, 50.0, 3600.0);
        let late = theis_drawdown(0.01, 0.001, 1e-4, 50.0, 86400.0);
        assert!(late > early);
    }

    #[test]
    fn cooper_jacob_agrees_with_theis_at_late_time() {
        // At late time / small u, Cooper-Jacob ≈ Theis
        let theis = theis_drawdown(0.01, 0.001, 1e-4, 10.0, 864_000.0);
        let cj = cooper_jacob_drawdown(0.01, 0.001, 1e-4, 10.0, 864_000.0);
        let rel_err = (theis - cj).abs() / theis;
        assert!(
            rel_err < 0.05,
            "Cooper-Jacob should agree within 5% at late time, got {:.1}%",
            rel_err * 100.0
        );
    }

    #[test]
    fn radius_of_influence_grows_with_time() {
        let r1 = radius_of_influence(0.001, 1e-4, 3600.0);
        let r2 = radius_of_influence(0.001, 1e-4, 86400.0);
        assert!(r2 > r1);
    }

    #[test]
    fn well_function_decreasing() {
        assert!(well_function(0.01) > well_function(0.1));
        assert!(well_function(0.1) > well_function(1.0));
    }

    // --- 1.1.1 audit regressions ---

    #[test]
    fn hjulstrom_erosion_continuous_with_sand_minimum() {
        // 1.1.0 jumped 0.52 → 5.0 m/s at 1 µm and 0.10 → 0.032 at 62.5 µm,
        // with its minimum at 62.5 µm.
        let mut prev = hjulstrom_erosion_velocity(1e-6);
        let mut d = 1e-6;
        let mut min = (f64::INFINITY, 0.0);
        while d < 1.0 {
            let v = hjulstrom_erosion_velocity(d);
            assert!((v / prev - 1.0).abs() < 0.02, "jump at {d}: {prev} -> {v}");
            if v < min.0 {
                min = (v, d);
            }
            prev = v;
            d *= 1.01;
        }
        assert!(min.1 > 2e-4 && min.1 < 6e-4, "minimum at {} m", min.1);
        assert!((min.0 - 0.2).abs() < 0.01);
        assert!(hjulstrom_erosion_velocity(-1.0).is_nan());
    }

    #[test]
    fn deposition_below_erosion_everywhere() {
        let mut d = 1e-6;
        while d < 1.0 {
            assert!(
                hjulstrom_deposition_velocity(d) < hjulstrom_erosion_velocity(d),
                "{d}"
            );
            d *= 1.1;
        }
        // Ferguson & Church reference values
        assert!((hjulstrom_deposition_velocity(1e-4) - 0.0075).abs() < 2e-4);
    }

    #[test]
    fn soulsby_whitehouse_threshold() {
        let cr = |d: f64| critical_shields_parameter(d, 2650.0, 1000.0, 1e-6, 9.81);
        assert!((cr(1e-4) - 0.077).abs() < 0.002, "{}", cr(1e-4));
        assert!((cr(5e-4) - 0.031).abs() < 0.001);
        assert!((cr(6.25e-5) - 0.105).abs() < 0.003);
        assert!((cr(0.1) - 0.055).abs() < 0.001); // gravel asymptote
        assert!(cr(1e-3).is_finite());
        assert!(critical_shields_parameter(1e-3, 900.0, 1000.0, 1e-6, 9.81).is_nan());
        // Fine sand near the old 0.047 threshold: θ = 0.06 is below θ_cr(0.1 mm)
        let tau = 0.06 * 1650.0 * 9.81 * 1e-4;
        assert!(!is_grain_mobile(tau, 2650.0, 1000.0, 1e-4, 9.81));
    }

    #[test]
    fn shields_undefined_for_buoyant_or_zero_grain() {
        assert!(shields_parameter(1.0, 900.0, 1000.0, 1e-3, 9.81).is_nan());
        assert!(shields_parameter(1.0, 2650.0, 1000.0, 0.0, 9.81).is_nan());
        assert!(!is_grain_mobile(1.0, 900.0, 1000.0, 1e-3, 9.81));
    }

    #[test]
    fn krieger_dougherty_viscosity() {
        let mu = |phi: f64| fluids::sediment_laden(phi).unwrap().viscosity / 1e-3;
        assert!((mu(0.3) - 2.75).abs() < 0.02, "{}", mu(0.3));
        assert!((mu(0.6) - 84.4).abs() < 0.5, "{}", mu(0.6));
        assert!((mu(0.01) - 1.025).abs() < 0.001); // Einstein limit
    }

    #[test]
    fn drawdown_invalid_inputs() {
        assert!(theis_drawdown(0.01, 0.0, 1e-4, 10.0, 3600.0).is_nan());
        assert!(theis_drawdown(0.01, 0.001, 1e-4, -1.0, 3600.0).is_nan());
        assert!(theis_drawdown(0.01, 0.001, 1e-4, f64::NAN, 3600.0).is_nan());
        assert_eq!(theis_drawdown(0.01, 0.001, 1e-4, 10.0, 0.0), 0.0);
        assert_eq!(
            theis_drawdown(0.01, 0.001, 1e-4, 0.0, 3600.0),
            f64::INFINITY
        );
        assert!(cooper_jacob_drawdown(0.01, 0.0, 1e-4, 10.0, 3600.0).is_nan());
        assert!(well_function(f64::NAN).is_nan());
        assert!(theis_drawdown(f64::NAN, 0.001, 1e-4, 10.0, 0.0).is_nan());
        assert_eq!(
            theis_drawdown(-0.01, 0.001, 1e-4, 0.0, 3600.0),
            f64::NEG_INFINITY
        );
        assert!(radius_of_influence(-1.0, 1e-4, 10.0).is_nan());
        assert_eq!(radius_of_influence(1e-3, 1e-4, 0.0), 0.0);
    }

    #[test]
    fn transport_regime_serde_roundtrip() {
        for r in [
            TransportRegime::Deposition,
            TransportRegime::Transport,
            TransportRegime::Erosion,
        ] {
            let back: TransportRegime =
                serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap();
            assert_eq!(r, back);
        }
    }
}
