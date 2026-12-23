//! Criterion benchmarks for khanij.
//!
//! Every input goes through `std::hint::black_box` so the compiler cannot
//! constant-fold the call (1.1.0's harness measured ~1–2 ns for many pure
//! functions because their constant arguments were folded away). Run with
//! `--all-features` (as `scripts/bench-history.sh` does) to include the
//! feature-gated groups.

use criterion::{Criterion, criterion_group};
use khanij::{
    // Core types
    CrystalSystem,
    // Tectonics
    EulerPole,
    Formula,
    GeologicalProcess,
    // Dating
    IsotopeSystem,
    // Geochemistry
    MajorOxides,
    Mineral,
    MohsHardness,
    Rock,
    RockType,
    // Stratigraphy
    SeaLevelCycle,
    // Sediment
    SedimentSink,
    SedimentSource,
    SoilComposition,
    SubductionZone,
    // Crystallography
    UnitCell,
    accommodation_space,
    alumina_saturation_index,
    // Glaciology
    basal_sliding_velocity,
    bragg_angle,
    // Rock
    bulk_density,
    bulk_density_from_minerals,
    c14_age,
    c14_fraction_remaining,
    // Weathering
    chemical_weathering_rate,
    // Timescale
    classify_age,
    // Hydrothermal
    classify_alteration,
    classify_asi,
    // Texture
    classify_grain_size,
    // Volcanic
    classify_magma,
    classify_ridge,
    classify_sorting,
    classify_tas,
    classify_vei,
    compute_budget,
    // Ore
    cutoff_grade,
    d_spacing,
    decay_constant,
    denudation_rate,
    eon_at_age,
    epoch_at_age,
    equilibrium_line_altitude,
    era_at_age,
    erosion_rate,
    eruption_column_height,
    estimated_ore_grade,
    fractional_crystallization,
    full_spreading_rate,
    glen_flow_law,
    half_life,
    ice_velocity_depth_integrated,
    is_economically_viable,
    isostatic_depression,
    isostatic_rebound_time,
    lava_flow_velocity,
    lithosphere_thickness,
    magma_viscosity,
    mass_balance,
    metal_solubility,
    mg_number,
    mm_to_phi,
    net_present_value,
    ocean_depth_m,
    ocean_floor_age,
    parent_remaining,
    period_at_age,
    phi_to_mm,
    physical_weathering_rate,
    porosity_from_density,
    precipitation_rate,
    pyroclastic_flow_runout,
    rock_cycle_next,
    sediment_delivery_ratio,
    sediment_production,
    sediment_supply_ratio,
    tonnage_grade_curve,
    transport_capacity,
};
use std::hint::black_box;

// ---------------------------------------------------------------------------
// Mineral & Hardness
// ---------------------------------------------------------------------------

fn bench_mineral_presets(c: &mut Criterion) {
    c.bench_function("mineral_preset_quartz", |b| b.iter(Mineral::quartz));
    c.bench_function("mineral_preset_diamond", |b| b.iter(Mineral::diamond));
}

fn bench_mohs_hardness(c: &mut Criterion) {
    let diamond = MohsHardness::new(10.0).unwrap();
    let quartz = MohsHardness::new(7.0).unwrap();
    c.bench_function("mohs_scratches", |b| {
        b.iter(|| black_box(&diamond).scratches(black_box(&quartz)))
    });
    c.bench_function("mohs_new_valid", |b| {
        b.iter(|| MohsHardness::new(black_box(5.5)))
    });
    c.bench_function("mohs_to_vickers", |b| {
        b.iter(|| black_box(&quartz).to_vickers())
    });
    c.bench_function("mohs_from_vickers", |b| {
        b.iter(|| MohsHardness::from_vickers(black_box(535.0)))
    });
}

// ---------------------------------------------------------------------------
// Crystal & Crystallography
// ---------------------------------------------------------------------------

fn bench_crystallography(c: &mut Criterion) {
    c.bench_function("crystal_symmetry_order", |b| {
        b.iter(|| black_box(CrystalSystem::Cubic).symmetry_order())
    });
    let cell = UnitCell::halite();
    let hkl = khanij::MillerIndex::new(1, 1, 1);
    c.bench_function("unit_cell_volume", |b| b.iter(|| black_box(&cell).volume()));
    c.bench_function("d_spacing_halite_111", |b| {
        b.iter(|| d_spacing(black_box(&cell), black_box(&hkl)))
    });
    c.bench_function("bragg_angle", |b| {
        b.iter(|| bragg_angle(black_box(2.82), black_box(1.5406)))
    });
}

// ---------------------------------------------------------------------------
// Rock
// ---------------------------------------------------------------------------

fn bench_rock(c: &mut Criterion) {
    c.bench_function("rock_cycle_next", |b| {
        b.iter(|| {
            rock_cycle_next(
                black_box(RockType::Igneous),
                black_box(GeologicalProcess::Weathering),
            )
        })
    });
    c.bench_function("rock_new_validated", |b| {
        b.iter(|| {
            Rock::new(
                black_box("Test"),
                black_box(RockType::Igneous),
                black_box(2.7),
                black_box(0.05),
                black_box(vec!["Quartz".into()]),
            )
        })
    });
    c.bench_function("bulk_density", |b| {
        b.iter(|| bulk_density(black_box(2.65), black_box(0.15), black_box(1.0)))
    });
    let minerals = [(2.65_f64, 0.30_f64), (2.56, 0.60), (2.82, 0.10)];
    c.bench_function("bulk_density_from_minerals", |b| {
        b.iter(|| {
            bulk_density_from_minerals(black_box(&minerals), black_box(0.01), black_box(0.001))
        })
    });
    c.bench_function("porosity_from_density", |b| {
        b.iter(|| porosity_from_density(black_box(2.25), black_box(2.65)))
    });
}

// ---------------------------------------------------------------------------
// Soil
// ---------------------------------------------------------------------------

fn bench_soil(c: &mut Criterion) {
    c.bench_function("soil_composition_new", |b| {
        b.iter(|| SoilComposition::new(black_box(0.4), black_box(0.4), black_box(0.2)))
    });
    let soil = SoilComposition::new(0.4, 0.4, 0.2).unwrap();
    c.bench_function("soil_texture_classify", |b| {
        b.iter(|| black_box(&soil).texture())
    });
}

// ---------------------------------------------------------------------------
// Texture
// ---------------------------------------------------------------------------

fn bench_texture(c: &mut Criterion) {
    c.bench_function("classify_grain_size", |b| {
        b.iter(|| classify_grain_size(black_box(0.5)))
    });
    c.bench_function("classify_sorting", |b| {
        b.iter(|| classify_sorting(black_box(0.5)))
    });
    c.bench_function("mm_to_phi", |b| b.iter(|| mm_to_phi(black_box(0.25))));
    c.bench_function("phi_to_mm", |b| b.iter(|| phi_to_mm(black_box(2.0))));
}

// ---------------------------------------------------------------------------
// Weathering
// ---------------------------------------------------------------------------

fn bench_weathering(c: &mut Criterion) {
    c.bench_function("physical_weathering_rate", |b| {
        b.iter(|| physical_weathering_rate(black_box(25.0), black_box(0.6)))
    });
    c.bench_function("chemical_weathering_rate", |b| {
        b.iter(|| chemical_weathering_rate(black_box(20.0), black_box(1200.0)))
    });
    c.bench_function("erosion_rate", |b| {
        b.iter(|| erosion_rate(black_box(40.0), black_box(15.0), black_box(0.5)))
    });
}

// ---------------------------------------------------------------------------
// Formula Parsing
// ---------------------------------------------------------------------------

fn bench_formula(c: &mut Criterion) {
    c.bench_function("formula_parse_simple", |b| {
        b.iter(|| Formula::parse(black_box("SiO2")))
    });
    c.bench_function("formula_parse_complex", |b| {
        b.iter(|| Formula::parse(black_box("Mg3Si4O10(OH)2")))
    });
    c.bench_function("formula_parse_hydrate", |b| {
        b.iter(|| Formula::parse(black_box("CaSO4·2H2O")))
    });
    c.bench_function("formula_parse_unicode", |b| {
        b.iter(|| Formula::parse(black_box("Mg₃Si₄O₁₀(OH)₂")))
    });
    c.bench_function("formula_parse_solid_solution", |b| {
        b.iter(|| Formula::parse(black_box("(Mg,Fe)2SiO4")))
    });
}

// ---------------------------------------------------------------------------
// Geochemistry
// ---------------------------------------------------------------------------

fn bench_geochemistry(c: &mut Criterion) {
    let oxides = MajorOxides {
        sio2: 72.0,
        tio2: 0.3,
        al2o3: 14.0,
        fe2o3: 1.5,
        feo: 1.0,
        mno: 0.05,
        mgo: 0.5,
        cao: 1.5,
        na2o: 3.5,
        k2o: 5.0,
        p2o5: 0.1,
        h2o: 0.5,
    };
    c.bench_function("major_oxides_tas", |b| {
        b.iter(|| black_box(&oxides).tas_classification())
    });
    c.bench_function("classify_tas", |b| {
        b.iter(|| classify_tas(black_box(52.0), black_box(5.0)))
    });
    c.bench_function("mg_number", |b| {
        b.iter(|| mg_number(black_box(5.0), black_box(3.0)))
    });
    c.bench_function("alumina_saturation_index", |b| {
        b.iter(|| {
            alumina_saturation_index(
                black_box(14.0),
                black_box(1.5),
                black_box(3.5),
                black_box(5.0),
            )
        })
    });
    c.bench_function("classify_asi", |b| b.iter(|| classify_asi(black_box(1.1))));
    c.bench_function("fractional_crystallization", |b| {
        b.iter(|| fractional_crystallization(black_box(100.0), black_box(0.5), black_box(2.0)))
    });
}

// ---------------------------------------------------------------------------
// Dating
// ---------------------------------------------------------------------------

fn bench_dating(c: &mut Criterion) {
    c.bench_function("c14_age", |b| b.iter(|| c14_age(black_box(0.5))));
    c.bench_function("c14_fraction_remaining", |b| {
        b.iter(|| c14_fraction_remaining(black_box(5730.0)))
    });
    c.bench_function("decay_constant", |b| {
        b.iter(|| decay_constant(black_box(4.47e9)))
    });
    c.bench_function("half_life", |b| b.iter(|| half_life(black_box(1.55e-10))));
    c.bench_function("parent_remaining", |b| {
        b.iter(|| parent_remaining(black_box(1.55e-10), black_box(1e9)))
    });
    c.bench_function("isotope_system_age", |b| {
        b.iter(|| black_box(IsotopeSystem::C14).age(black_box(1.0)))
    });
}

// ---------------------------------------------------------------------------
// Timescale
// ---------------------------------------------------------------------------

fn bench_timescale(c: &mut Criterion) {
    c.bench_function("classify_age", |b| b.iter(|| classify_age(black_box(66.0))));
    c.bench_function("period_at_age", |b| {
        b.iter(|| period_at_age(black_box(150.0)))
    });
    c.bench_function("era_at_age", |b| b.iter(|| era_at_age(black_box(150.0))));
    c.bench_function("eon_at_age", |b| b.iter(|| eon_at_age(black_box(150.0))));
    c.bench_function("epoch_at_age", |b| b.iter(|| epoch_at_age(black_box(5.0))));
}

// ---------------------------------------------------------------------------
// Tectonics
// ---------------------------------------------------------------------------

fn bench_tectonics(c: &mut Criterion) {
    let pole = EulerPole {
        latitude_deg: 62.0,
        longitude_deg: -41.0,
        omega_deg_per_myr: 0.95,
    };
    c.bench_function("euler_pole_velocity", |b| {
        b.iter(|| black_box(&pole).velocity_mm_yr(black_box(30.0)))
    });
    c.bench_function("full_spreading_rate", |b| {
        b.iter(|| full_spreading_rate(black_box(25.0)))
    });
    c.bench_function("classify_ridge", |b| {
        b.iter(|| classify_ridge(black_box(50.0)))
    });
    c.bench_function("ocean_floor_age", |b| {
        b.iter(|| ocean_floor_age(black_box(500.0), black_box(25.0)))
    });
    c.bench_function("ocean_depth_m", |b| {
        b.iter(|| ocean_depth_m(black_box(80.0)))
    });
    c.bench_function("lithosphere_thickness", |b| {
        b.iter(|| lithosphere_thickness(black_box(80.0)))
    });
    let sz = SubductionZone {
        dip_deg: 45.0,
        convergence_rate_mm_yr: 60.0,
        plate_age_ma: 80.0,
    };
    c.bench_function("slab_depth_km", |b| {
        b.iter(|| black_box(&sz).slab_depth_km(black_box(200.0)))
    });
}

// ---------------------------------------------------------------------------
// Glaciology
// ---------------------------------------------------------------------------

fn bench_glaciology(c: &mut Criterion) {
    c.bench_function("glen_flow_law", |b| {
        b.iter(|| glen_flow_law(black_box(100_000.0), black_box(-10.0), black_box(3.0)))
    });
    c.bench_function("basal_sliding_velocity", |b| {
        b.iter(|| basal_sliding_velocity(black_box(100_000.0), black_box(500_000.0)))
    });
    c.bench_function("mass_balance", |b| {
        b.iter(|| mass_balance(black_box(2.0), black_box(3.0)))
    });
    c.bench_function("equilibrium_line_altitude", |b| {
        b.iter(|| equilibrium_line_altitude(black_box(4000.0), black_box(2000.0)))
    });
    c.bench_function("isostatic_depression", |b| {
        b.iter(|| isostatic_depression(black_box(3000.0)))
    });
    c.bench_function("isostatic_rebound_time", |b| {
        b.iter(|| isostatic_rebound_time(black_box(300.0), black_box(1e21)))
    });
    c.bench_function("ice_velocity_depth_integrated", |b| {
        b.iter(|| {
            ice_velocity_depth_integrated(black_box(0.05), black_box(500.0), black_box(-10.0))
        })
    });
}

// ---------------------------------------------------------------------------
// Volcanic
// ---------------------------------------------------------------------------

fn bench_volcanic(c: &mut Criterion) {
    c.bench_function("classify_vei", |b| b.iter(|| classify_vei(black_box(1e9))));
    c.bench_function("classify_magma", |b| {
        b.iter(|| classify_magma(black_box(65.0)))
    });
    c.bench_function("magma_viscosity", |b| {
        b.iter(|| magma_viscosity(black_box(65.0), black_box(1000.0)))
    });
    c.bench_function("eruption_column_height", |b| {
        b.iter(|| eruption_column_height(black_box(1e6)))
    });
    c.bench_function("lava_flow_velocity", |b| {
        b.iter(|| {
            lava_flow_velocity(
                black_box(10.0),
                black_box(100.0),
                black_box(5.0),
                black_box(2700.0),
            )
        })
    });
    c.bench_function("pyroclastic_flow_runout", |b| {
        b.iter(|| pyroclastic_flow_runout(black_box(25.0), black_box(10.0)))
    });
}

// ---------------------------------------------------------------------------
// Stratigraphy
// ---------------------------------------------------------------------------

fn bench_stratigraphy(c: &mut Criterion) {
    let cycle = SeaLevelCycle {
        amplitude_m: 50.0,
        period_years: 100_000.0,
    };
    c.bench_function("sea_level_at", |b| {
        b.iter(|| black_box(&cycle).sea_level_at(black_box(25_000.0)))
    });
    c.bench_function("classify_systems_tract", |b| {
        b.iter(|| SeaLevelCycle::classify_systems_tract(black_box(0.25)))
    });
    c.bench_function("accommodation_space", |b| {
        b.iter(|| accommodation_space(black_box(10.0), black_box(5.0)))
    });
    c.bench_function("sediment_supply_ratio", |b| {
        b.iter(|| sediment_supply_ratio(black_box(15.0), black_box(10.0)))
    });
}

// ---------------------------------------------------------------------------
// Sediment
// ---------------------------------------------------------------------------

fn bench_sediment(c: &mut Criterion) {
    c.bench_function("sediment_production", |b| {
        b.iter(|| {
            sediment_production(
                black_box(0.01),
                black_box(2650.0),
                black_box(1e6),
                black_box(0.001),
            )
        })
    });
    c.bench_function("transport_capacity", |b| {
        b.iter(|| {
            transport_capacity(
                black_box(50.0),
                black_box(0.01),
                black_box(10.0),
                black_box(1.5),
                black_box(1.0),
            )
        })
    });
    c.bench_function("sediment_delivery_ratio", |b| {
        b.iter(|| sediment_delivery_ratio(black_box(100.0)))
    });
    c.bench_function("denudation_rate", |b| {
        b.iter(|| denudation_rate(black_box(5000.0), black_box(1e8), black_box(2650.0)))
    });
    let sources = vec![SedimentSource {
        name: "Hillslope".into(),
        production_rate: 1000.0,
        grain_fractions: [0.3, 0.3, 0.2, 0.1, 0.1],
    }];
    let sinks = vec![SedimentSink {
        name: "Floodplain".into(),
        capacity: 500.0,
        accumulated: 0.0,
    }];
    c.bench_function("compute_budget", |b| {
        b.iter(|| compute_budget(black_box(&sources), black_box(800.0), black_box(&sinks)))
    });
}

// ---------------------------------------------------------------------------
// Hydrothermal
// ---------------------------------------------------------------------------

fn bench_hydrothermal(c: &mut Criterion) {
    c.bench_function("classify_alteration", |b| {
        b.iter(|| classify_alteration(black_box(350.0)))
    });
    c.bench_function("metal_solubility", |b| {
        b.iter(|| metal_solubility(black_box(400.0), black_box(300.0)))
    });
    c.bench_function("precipitation_rate", |b| {
        b.iter(|| precipitation_rate(black_box(400.0), black_box(300.0)))
    });
    c.bench_function("estimated_ore_grade", |b| {
        b.iter(|| {
            estimated_ore_grade(
                black_box(1.0),
                black_box(400.0),
                black_box(300.0),
                black_box(0.1),
                black_box(0.001),
            )
        })
    });
}

// ---------------------------------------------------------------------------
// Ore
// ---------------------------------------------------------------------------

fn bench_ore(c: &mut Criterion) {
    c.bench_function("is_economically_viable", |b| {
        b.iter(|| {
            is_economically_viable(
                black_box(0.05),
                black_box(1_000_000.0),
                black_box(5000.0),
                black_box(100_000_000.0),
            )
        })
    });
    c.bench_function("cutoff_grade", |b| {
        b.iter(|| cutoff_grade(black_box(60_000_000.0), black_box(50.0), black_box(0.90)))
    });
    c.bench_function("net_present_value", |b| {
        b.iter(|| {
            net_present_value(
                black_box(10_000_000.0),
                black_box(7_000_000.0),
                black_box(0.08),
                black_box(10.0),
            )
        })
    });
    let blocks: Vec<(f64, f64)> = (0..100)
        .map(|i| (1000.0, 0.001 + 0.001 * i as f64))
        .collect();
    c.bench_function("tonnage_grade_curve_100_blocks", |b| {
        b.iter(|| tonnage_grade_curve(black_box(&blocks), black_box(20)))
    });
}

// ---------------------------------------------------------------------------
// Feature-gated benchmarks
// ---------------------------------------------------------------------------

#[cfg(feature = "fluids")]
fn bench_hydrology(c: &mut Criterion) {
    use khanij::{
        darcy_flow, hjulstrom_deposition_velocity, hjulstrom_erosion_velocity, is_grain_mobile,
        shields_parameter, stokes_settling_velocity, theis_drawdown, transport_regime,
        well_function,
    };
    c.bench_function("hjulstrom_erosion_velocity", |b| {
        b.iter(|| hjulstrom_erosion_velocity(black_box(1e-5)))
    });
    c.bench_function("hjulstrom_deposition_velocity", |b| {
        b.iter(|| hjulstrom_deposition_velocity(black_box(5e-4)))
    });
    c.bench_function("stokes_settling_velocity", |b| {
        b.iter(|| {
            stokes_settling_velocity(
                black_box(2650.0),
                black_box(1000.0),
                black_box(0.0005),
                black_box(0.001),
                black_box(9.81),
            )
        })
    });
    c.bench_function("darcy_flow", |b| {
        b.iter(|| darcy_flow(black_box(1e-6), black_box(0.01), black_box(100.0)))
    });
    c.bench_function("well_function", |b| {
        b.iter(|| well_function(black_box(0.01)))
    });
    c.bench_function("theis_drawdown", |b| {
        b.iter(|| {
            theis_drawdown(
                black_box(0.01),
                black_box(0.001),
                black_box(1e-4),
                black_box(10.0),
                black_box(86400.0),
            )
        })
    });
    c.bench_function("shields_parameter", |b| {
        b.iter(|| {
            shields_parameter(
                black_box(5.0),
                black_box(2650.0),
                black_box(1000.0),
                black_box(0.001),
                black_box(9.81),
            )
        })
    });
    c.bench_function("is_grain_mobile", |b| {
        b.iter(|| {
            is_grain_mobile(
                black_box(5.0),
                black_box(2650.0),
                black_box(1000.0),
                black_box(0.001),
                black_box(9.81),
            )
        })
    });
    c.bench_function("transport_regime", |b| {
        b.iter(|| transport_regime(black_box(0.001), black_box(0.5)))
    });
}

#[cfg(feature = "thermodynamics")]
fn bench_geothermal(c: &mut Criterion) {
    use khanij::{
        classify_facies, contact_aureole_temperature, facies_at_depth, heat_flux, heat_stored,
        intrusion_cooling, lithostatic_pressure, rock_thermal_diffusivity, temperature_at_depth,
    };
    c.bench_function("intrusion_cooling_time", |b| {
        b.iter(|| {
            khanij::geothermal::intrusion_cooling_time(
                black_box(1473.15),
                black_box(573.15),
                black_box(800.0),
                black_box(50.0),
                black_box(1e-6),
            )
        })
    });
    c.bench_function("heat_flux", |b| {
        b.iter(|| {
            heat_flux(
                black_box(3.0),
                black_box(1.0),
                black_box(373.15),
                black_box(288.15),
                black_box(1000.0),
            )
        })
    });
    c.bench_function("temperature_at_depth", |b| {
        b.iter(|| temperature_at_depth(black_box(288.15), black_box(0.025), black_box(1000.0)))
    });
    c.bench_function("rock_thermal_diffusivity", |b| {
        b.iter(|| rock_thermal_diffusivity(black_box(3.0), black_box(2700.0), black_box(790.0)))
    });
    c.bench_function("heat_stored", |b| {
        b.iter(|| heat_stored(black_box(1000.0), black_box(790.0), black_box(100.0)))
    });
    c.bench_function("lithostatic_pressure", |b| {
        b.iter(|| lithostatic_pressure(black_box(2700.0), black_box(9.81), black_box(5000.0)))
    });
    c.bench_function("classify_facies", |b| {
        b.iter(|| classify_facies(black_box(500.0), black_box(0.5)))
    });
    c.bench_function("facies_at_depth", |b| {
        b.iter(|| {
            facies_at_depth(
                black_box(20_000.0),
                black_box(25.0),
                black_box(288.15),
                black_box(2700.0),
            )
        })
    });
    c.bench_function("intrusion_cooling", |b| {
        b.iter(|| {
            intrusion_cooling(
                black_box(1473.15),
                black_box(573.15),
                black_box(500.0),
                black_box(1e-6),
                black_box(1e6),
            )
        })
    });
    c.bench_function("contact_aureole_temperature", |b| {
        b.iter(|| {
            contact_aureole_temperature(
                black_box(100.0),
                black_box(500.0),
                black_box(1473.15),
                black_box(573.15),
            )
        })
    });
}

#[cfg(feature = "mechanics")]
fn bench_rock_mechanics(c: &mut Criterion) {
    use khanij::{
        brittle_ductile_transition_depth, granite_material, mohr_coulomb_strength,
        mohr_coulomb_to_drucker_prager, p_wave_velocity, s_wave_velocity, vp_vs_ratio,
    };
    let mat = granite_material();
    c.bench_function("granite_material", |b| b.iter(granite_material));
    c.bench_function("p_wave_velocity", |b| {
        b.iter(|| p_wave_velocity(black_box(&mat)))
    });
    c.bench_function("s_wave_velocity", |b| {
        b.iter(|| s_wave_velocity(black_box(&mat)))
    });
    c.bench_function("vp_vs_ratio", |b| b.iter(|| vp_vs_ratio(black_box(&mat))));
    c.bench_function("mohr_coulomb_strength", |b| {
        b.iter(|| {
            mohr_coulomb_strength(
                black_box(50e6),
                black_box(10e6),
                black_box(std::f64::consts::FRAC_PI_6),
            )
        })
    });
    c.bench_function("mohr_coulomb_to_drucker_prager", |b| {
        b.iter(|| {
            mohr_coulomb_to_drucker_prager(black_box(std::f64::consts::FRAC_PI_6), black_box(10e6))
        })
    });
    c.bench_function("brittle_ductile_transition_depth", |b| {
        b.iter(|| {
            brittle_ductile_transition_depth(
                black_box(&mat),
                black_box(10e6),
                black_box(std::f64::consts::FRAC_PI_6),
                black_box(9.81),
            )
        })
    });
}

#[cfg(feature = "chemistry")]
fn bench_stability(c: &mut Criterion) {
    use khanij::{
        equilibrium_temperature, gibbs_formation, is_reaction_spontaneous, reaction_gibbs,
        stable_polymorph,
    };
    c.bench_function("mineral_weathering_rate", |b| {
        b.iter(|| khanij::mineral_weathering_rate(black_box("Olivine"), black_box(288.15)))
    });
    c.bench_function("gibbs_formation", |b| {
        b.iter(|| gibbs_formation(black_box("SiO2(s)")))
    });
    c.bench_function("stable_polymorph", |b| {
        b.iter(|| {
            stable_polymorph(
                black_box("SiO2(s)"),
                black_box("CaCO3(s)"),
                black_box(800.0),
            )
        })
    });
    c.bench_function("reaction_gibbs", |b| {
        b.iter(|| {
            reaction_gibbs(
                black_box(&[("Fe2O3(s)", 1.0)]),
                black_box(&[("Fe(s)", 2.0), ("O2(g)", 1.5)]),
            )
        })
    });
    c.bench_function("is_reaction_spontaneous", |b| {
        b.iter(|| {
            is_reaction_spontaneous(
                black_box(&[("Fe2O3(s)", 1.0)]),
                black_box(&[("Fe(s)", 2.0), ("O2(g)", 1.5)]),
            )
        })
    });
    c.bench_function("equilibrium_temperature", |b| {
        b.iter(|| {
            equilibrium_temperature(
                black_box(&[("CaO(s)", 1.0), ("CO2(g)", 1.0)]),
                black_box(&[("CaCO3(s)", 1.0)]),
            )
        })
    });
}

// ---------------------------------------------------------------------------
// Bridge, grid, and functions changed in the 1.1.1 audit
// ---------------------------------------------------------------------------

fn bench_bridge(c: &mut Criterion) {
    use khanij::bridge::*;
    c.bench_function("bridge_mohs_to_vickers", |b| {
        b.iter(|| mohs_to_vickers(black_box(7.3)))
    });
    c.bench_function("bridge_porosity_to_permeability", |b| {
        b.iter(|| porosity_to_permeability(black_box(0.2), black_box(5e-4)))
    });
    c.bench_function("bridge_elastic_to_p_wave", |b| {
        b.iter(|| elastic_to_p_wave_velocity(black_box(50e9), black_box(2700.0)))
    });
    c.bench_function("bridge_depth_to_temperature", |b| {
        b.iter(|| depth_to_temperature(black_box(15.0), black_box(3000.0), black_box(25.0)))
    });
    c.bench_function("bridge_element_to_oxide_pct", |b| {
        b.iter(|| element_to_oxide_pct(black_box(28.2), black_box(8.2)))
    });
}

fn bench_audit_changes(c: &mut Criterion) {
    use khanij::{
        GeologicGrid, GeologicUnit, IsochronPoint, StratigraphicColumn, StrikeDip, isochron_age,
    };
    c.bench_function("mohs_to_vickers_fractional", |b| {
        let h = MohsHardness::new(6.5).unwrap();
        b.iter(|| black_box(&h).to_vickers())
    });
    c.bench_function("formula_parse_muscovite", |b| {
        b.iter(|| Formula::parse(black_box("KAl2(AlSi3O10)(OH)2")))
    });
    let quartz = UnitCell::quartz();
    let hkl101 = khanij::MillerIndex::new(1, 0, 1);
    c.bench_function("d_spacing_quartz_101", |b| {
        b.iter(|| d_spacing(black_box(&quartz), black_box(&hkl101)))
    });
    let sandy_clay = SoilComposition::new(0.55, 0.08, 0.37).unwrap();
    c.bench_function("soil_texture_sandy_clay", |b| {
        b.iter(|| black_box(&sandy_clay).texture())
    });
    c.bench_function("classify_tas_trachyte", |b| {
        b.iter(|| classify_tas(black_box(66.0), black_box(10.0)))
    });
    c.bench_function("classify_tas_off_diagram", |b| {
        b.iter(|| classify_tas(black_box(80.0), black_box(12.0)))
    });
    c.bench_function("k_ar_age", |b| {
        b.iter(|| black_box(IsotopeSystem::K40Ar40).age(black_box(0.005974)))
    });
    let pts: Vec<IsochronPoint> = [0.1, 0.8, 2.5, 6.0, 9.0, 12.0]
        .iter()
        .map(|&x| IsochronPoint {
            x,
            y: 0.7035 + 0.0141 * x,
        })
        .collect();
    c.bench_function("isochron_age_6_points", |b| {
        b.iter(|| isochron_age(black_box(IsotopeSystem::Rb87Sr87), black_box(&pts)))
    });
    let sd = StrikeDip {
        strike_deg: -100.0,
        dip_deg: 30.0,
    };
    c.bench_function("dip_direction", |b| {
        b.iter(|| black_box(&sd).dip_direction())
    });
    let mut grid = GeologicGrid::new(64, 64, 10.0);
    grid.fill(GeologicUnit {
        name: "Granite".into(),
        rock_type: "igneous".into(),
        age_ma: 300.0,
    });
    c.bench_function("grid_get", |b| {
        b.iter(|| black_box(&grid).get(black_box(31), black_box(17)).is_some())
    });
    let mut col = StratigraphicColumn::new();
    for i in 0..64 {
        col.add_layer(format!("L{i}"), 1.0 + f64::from(i % 5), "shale".into());
    }
    c.bench_function("layer_at_depth_64_layers", |b| {
        b.iter(|| black_box(&col).layer_at_depth(black_box(150.0)).is_some())
    });
    c.bench_function("stratigraphic_column_build_64", |b| {
        b.iter(|| {
            let mut col = StratigraphicColumn::new();
            for _ in 0..64 {
                col.add_layer(String::new(), black_box(2.0), String::new());
            }
            col
        })
    });
}

// BEGIN 1.1.1-ONLY APIS (stripped for A/B runs against 1.1.0)
fn bench_new_api(c: &mut Criterion) {
    use khanij::{
        GeologicGrid, alkalinity_index, c14_conventional_age, classify_shand, try_classify_tas,
    };
    c.bench_function("try_classify_tas", |b| {
        b.iter(|| try_classify_tas(black_box(52.0), black_box(5.0)))
    });
    c.bench_function("classify_shand", |b| {
        b.iter(|| {
            classify_shand(
                black_box(10.0),
                black_box(0.3),
                black_box(5.5),
                black_box(4.5),
            )
        })
    });
    c.bench_function("alkalinity_index", |b| {
        b.iter(|| alkalinity_index(black_box(10.0), black_box(5.5), black_box(4.5)))
    });
    c.bench_function("c14_conventional_age", |b| {
        b.iter(|| c14_conventional_age(black_box(0.5)))
    });
    let cycle = SeaLevelCycle {
        amplitude_m: 50.0,
        period_years: 100_000.0,
    };
    c.bench_function("systems_tract_at", |b| {
        b.iter(|| black_box(&cycle).systems_tract_at(black_box(130_000.0)))
    });
    c.bench_function("isostatic_relaxation_time", |b| {
        b.iter(|| khanij::glaciology::isostatic_relaxation_time(black_box(1e21), black_box(3.0e6)))
    });
    c.bench_function("grid_try_new_64", |b| {
        b.iter(|| GeologicGrid::try_new(black_box(64), black_box(64), black_box(10.0)))
    });
    #[cfg(feature = "fluids")]
    c.bench_function("critical_shields_parameter", |b| {
        b.iter(|| {
            khanij::critical_shields_parameter(
                black_box(5e-4),
                black_box(2650.0),
                black_box(1000.0),
                black_box(1e-6),
                black_box(9.81),
            )
        })
    });
}
// END 1.1.1-ONLY APIS

#[cfg(feature = "weather")]
fn bench_weather(c: &mut Criterion) {
    use khanij::{
        chemical_weathering_from_climate, erosion_from_climate, freeze_thaw_cycles,
        physical_weathering_from_climate, weathering_intensity,
    };
    let state = badal::AtmosphericState::new(288.15, 101_325.0, 70.0, 0.0).unwrap();
    c.bench_function("physical_weathering_from_climate", |b| {
        b.iter(|| physical_weathering_from_climate(black_box(&state)))
    });
    c.bench_function("chemical_weathering_from_climate", |b| {
        b.iter(|| chemical_weathering_from_climate(black_box(&state)))
    });
    c.bench_function("erosion_from_climate", |b| {
        b.iter(|| erosion_from_climate(black_box(&state), black_box(15.0), black_box(0.5)))
    });
    c.bench_function("freeze_thaw_cycles", |b| {
        b.iter(|| freeze_thaw_cycles(black_box(&state)))
    });
    c.bench_function("weathering_intensity", |b| {
        b.iter(|| weathering_intensity(black_box(&state)))
    });
}

#[cfg(feature = "soorat-compat")]
fn bench_soorat(c: &mut Criterion) {
    use khanij::integration::soorat::{CrystalVisualization, GeologicGridVisualization};
    use khanij::{GeologicGrid, GeologicUnit};
    let mut grid = GeologicGrid::new(64, 64, 10.0);
    for y in 0..64 {
        for x in 0..64 {
            grid.set(
                x,
                y,
                GeologicUnit {
                    name: String::new(),
                    rock_type: ["granite", "basalt", "shale", "marble"][(x + y) % 4].into(),
                    age_ma: 100.0,
                },
            );
        }
    }
    c.bench_function("soorat_grid_viz_64x64", |b| {
        b.iter(|| GeologicGridVisualization::from_grid(black_box(&grid)))
    });
    let cell = UnitCell::new(8.56, 12.96, 7.21, 90.0, 116.1, 90.0);
    c.bench_function("soorat_crystal_viz", |b| {
        b.iter(|| {
            CrystalVisualization::from_unit_cell(
                black_box(&cell),
                black_box(CrystalSystem::Monoclinic),
            )
        })
    });
}

// ---------------------------------------------------------------------------
// Groups
// ---------------------------------------------------------------------------

criterion_group!(
    core_benches,
    bench_mineral_presets,
    bench_mohs_hardness,
    bench_crystallography,
    bench_rock,
    bench_soil,
    bench_texture,
    bench_weathering,
    bench_formula,
    bench_geochemistry,
    bench_dating,
    bench_timescale,
    bench_tectonics,
    bench_glaciology,
    bench_volcanic,
    bench_stratigraphy,
    bench_sediment,
    bench_hydrothermal,
    bench_ore,
    bench_bridge,
    bench_audit_changes,
);
// BEGIN 1.1.1-ONLY APIS
criterion_group!(new_api_benches, bench_new_api);
// END 1.1.1-ONLY APIS

#[cfg(feature = "fluids")]
criterion_group!(fluids_benches, bench_hydrology);
#[cfg(feature = "thermodynamics")]
criterion_group!(thermo_benches, bench_geothermal);
#[cfg(feature = "mechanics")]
criterion_group!(mechanics_benches, bench_rock_mechanics);
#[cfg(feature = "chemistry")]
criterion_group!(chemistry_benches, bench_stability);
#[cfg(feature = "weather")]
criterion_group!(weather_benches, bench_weather);
#[cfg(feature = "soorat-compat")]
criterion_group!(soorat_benches, bench_soorat);

// `criterion_main!` cannot take cfg-gated groups, so this is its expansion
// with each feature group run when its feature is enabled. (1.1.0 ran the
// feature groups only when all four were enabled at once.)
fn main() {
    core_benches();
    // BEGIN 1.1.1-ONLY APIS
    new_api_benches();
    // END 1.1.1-ONLY APIS
    #[cfg(feature = "fluids")]
    fluids_benches();
    #[cfg(feature = "thermodynamics")]
    thermo_benches();
    #[cfg(feature = "mechanics")]
    mechanics_benches();
    #[cfg(feature = "chemistry")]
    chemistry_benches();
    #[cfg(feature = "weather")]
    weather_benches();
    #[cfg(feature = "soorat-compat")]
    soorat_benches();
    Criterion::default().configure_from_args().final_summary();
}
