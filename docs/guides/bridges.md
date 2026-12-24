# The bridges

khanij's core needs only the standard library. What it does together with another AGNOS library is a bundle of its own, included after that
library's and khanij's. A program may take several: every library's bundle first, then khanij's, then the bridges.

## Chemistry, on kimiya

```toml
[deps.hisab]
git = "https://github.com/MacCracken/hisab.git"
tag = "3.6.0"
modules = ["dist/hisab.cyr"]

[deps.kimiya]
git = "https://github.com/MacCracken/kimiya.git"
tag = "2.0.3"
modules = ["dist/kimiya.cyr"]

[deps.khanij]
git = "https://github.com/MacCracken/khanij.git"
tag = "2.1.0"
modules = ["dist/khanij.cyr", "dist/khanij-chemistry.cyr"]
```

Reactions take their products first, then their reactants, each as `KhanijSpecies` one after the other:

```cyrius
var water: KhanijSpecies;
water.formula = "H2O(l)"; water.amount = 1.0;
var steam: KhanijSpecies;
steam.formula = "H2O(g)"; steam.amount = 1.0;
var e, condenses = khanij_is_reaction_spontaneous(&water, 1, &steam, 1);
if (e != KHANIJ_OK || condenses != 1) { return 1; }
```

It has the energies and entropies of formation, reactions and their equilibrium temperature, the stabler of two phases, a mineral or a formula
as a kimiya molecule (`khanij_mineral_molecule`, `khanij_formula_to_molecule`), lattice energies and ionic radii. Molar masses need no bridge:
`khanij_mineral_molecular_weight` and `khanij_formula_molecular_weight` are in the core, on the CIAAW's weights of 2024: all digits of the standard
value, or the abridged one where the weight is an interval.

- Amounts are signed: a negative one counts on the other side.
- Which of two phases is stabler is asked of two phases of one composition, at 0 K or above. Anything else is `KHANIJ_ERR_DOMAIN`.
- The energies and entropies are kimiya's but for 35 substances, which have later evaluations
  ([values and reasons](../adr/003-divergences.md#e-the-bridge-to-kimiya)): magnesite, calcite, lime, calcium, Na₂CO₃, nahcolite, Na₂O, NaOH, K, K₂O,
  KCl, KNO₃, hematite, tenorite, zincite, witherite, barite, sulfur; NO, NO₂, HNO₃, NH₃, NH₄Cl, HF, HBr; methane, ethane, propane, butane, acetylene,
  formaldehyde, methanol, ethanol, acetic acid and glucose. Only khanij's functions have them: `lookup_thermochem` and kimiya's own reactions keep the
  old ones, so do not mix the two in one sum.
- Ionic radii are Shannon's effective ones (1976) for six neighbours, and of the high-spin state for Fe²⁺, Fe³⁺, Mn²⁺ and Co²⁺. Sn²⁺ is not in his table
  and gives `KHANIJ_ERR_NOT_FOUND`.
- A molecule's list of atoms stays allocated until the arena it was made in is reset ([memory](getting-started.md#memory)).

## Fluids, on pravash

```toml
[deps.pravash]
git = "https://github.com/MacCracken/pravash.git"
tag = "2.0.1"
modules = ["dist/pravash.cyr"]

[deps.khanij]
git = "https://github.com/MacCracken/khanij.git"
tag = "2.1.0"
modules = ["dist/khanij.cyr", "dist/khanij-fluids.cyr"]
```

```cyrius
var brine: KhanijFluid;
var material: PvFluidMaterial;
if (khanij_fluid_brine(0.1, &brine) != KHANIJ_OK) { return 1; }
if (khanij_fluid_material(&brine, &material) != KHANIJ_OK) { return 1; }
```

`khanij_surface_water_config` sets standard gravity, 9.80665 m/s². Darcy, Theis, Shields and the settling of grains are in the core.

## Mechanics, on dravya

```toml
[deps.dravya]
git = "https://github.com/MacCracken/dravya.git"
tag = "2.2.0"
modules = ["dist/dravya.cyr"]

[deps.khanij]
git = "https://github.com/MacCracken/khanij.git"
tag = "2.1.0"
modules = ["dist/khanij.cyr", "dist/khanij-mechanics.cyr"]
```

A rock goes to dravya as a material, and dravya's stress comes back for khanij's failure envelope:

```cyrius
var granite: KhanijMaterial;
var solid: DravyaMaterial;
khanij_material_granite(&granite);
if (khanij_material_to_dravya(&granite, &solid) != KHANIJ_OK) { return 1; }
var heat: f64 = dravya_material_thermal_stress(&solid, 200.0);      # 200 K warmer, and held at both ends
fmt_float(heat / 1000000.0, 1);               # 80.0
println(" MPa");

const COHESION = 10000000.0;                  # of a jointed rock. Intact granite has more
var pressed: DravyaStress;
var s: KhanijStress;
dravya_stress_uniaxial(&pressed, -heat);      # compression is below 0, in both libraries
if (khanij_stress_from_dravya(&pressed, &s) != KHANIJ_OK) { return 1; }
if (khanij_mohr_coulomb_failure(&s, COHESION, 0.5235987755982988) != 1) { return 1; }         # it breaks, at 30° of friction
```

- **Strengths.** A rock breaks and does not yield, so `khanij_material_to_dravya` gives its tensile strength for both of dravya's strengths, as dravya
  has it for glass and concrete. The compressive strength has no place in dravya's record. Everything in dravya that goes by a strength therefore takes a
  rock to be as weak in compression as in tension: its von Mises and Tresca checks, `dravya_elastic_perfectly_plastic_material`, and in its bundle for
  ushma `dravya_max_thermal_delta_t`, `dravya_find_thermal_yield_1d`, `dravya_find_thermal_yield_2d_with` and `dravya_transient_thermal_stress_1d`.
  Granite held in its plane yields there at 22.5 K, warmer or colder.
- **Under pressure** ask `khanij_mohr_coulomb_failure`. `dravya_drucker_prager_check`, with the two numbers of
  `khanij_mohr_coulomb_to_drucker_prager`, agrees with it only where the two lesser pressures are equal. Elsewhere it takes the rock for stronger: three
  times at 30° when it is pressed equally from two sides, and without a limit from 36.87° on.
- **Where any side is in tension** ask both `khanij_mohr_coulomb_failure` and whether the greatest principal stress, the first of
  `khanij_principal_stresses`, is past the tensile strength. The rock breaks when either says so: the envelope has no tension cut-off, and a jointed rock
  of little cohesion fails by it below the tensile strength of the preset, which is intact rock's. Von Mises and Tresca do not see a tension that is
  equal on all sides.
- `khanij_material_from_dravya` takes the compressive strength as an argument, since dravya does not know it, and a NaN where you do not either: the
  seismic velocities do without. dravya's yield strength does not cross, so keep the original for its yield checks. With a table of materials over
  temperature (`dravya_temp_material_at`) it gives the waves of hot rock.
- The name of a material is not copied. Keep what owns it, a string of yours, a material or dravya's table over temperature, for as long as either
  material is used.
- A material passes between the libraries by these two functions, not by its JSON: `yield_strength` is the compressive strength in khanij's.
- The stiffness of a rock from its minerals needs no bridge: `dravya_mixture_hashin_shtrikman` and its neighbours take plain numbers.

## Weather, on badal

```toml
[deps.hisab]
git = "https://github.com/MacCracken/hisab.git"
tag = "3.6.0"
modules = ["dist/hisab.cyr"]

[deps.badal]
git = "https://github.com/MacCracken/badal.git"
tag = "2.0.0"
modules = ["dist/badal.cyr"]

[deps.khanij]
git = "https://github.com/MacCracken/khanij.git"
tag = "2.1.0"
modules = ["dist/khanij.cyr", "dist/khanij-weather.cyr"]
```

```cyrius
var sky: BadalAtmosphericState;
var air: KhanijAtmosphere;
badal_atmospheric_state_at_altitude(&sky, 2000.0);
if (khanij_atmosphere_from_badal(&sky, &air) != KHANIJ_OK) { return 1; }
var cycles: f64 = khanij_freeze_thaw_cycles(&air);
fmt_float(cycles, 3);                         # 0.923
println(" freezes and thaws a day");
```

The state has the same four fields on both sides, and the same states are possible. badal's standard atmosphere has 50 % humidity at every altitude:
set the measured one, since all five of khanij's functions of the climate read it. The frost cycles are proportional to it, and the others guess the rain
or the day's range of temperature from it. Where badal has the number itself, give that to the function underneath, which needs no bridge:

| Instead of | Use | With badal's |
|---|---|---|
| `khanij_erosion_from_climate` | `khanij_erosion_rate`, rain in mm/h | `badal_rain_rate` |
| `khanij_chemical_weathering_from_climate` | `khanij_chemical_weathering_rate`, °C and the year's rain in mm | `badal_accumulation`, summed over the year |
| `khanij_physical_weathering_from_climate` | `khanij_physical_weathering_rate`, the day's range in °C and a moisture of 0 to 1 | `badal_diurnal_temperature_range` |

## Heat, on ushma

There is no bridge to ushma, since its functions of heat take plain numbers. Its grids want a diffusivity, which `khanij_rock_thermal_diffusivity` gives.
A `UsMaterial` of a rock comes by way of dravya: `dravya_to_thermal_material`, in dravya's own bundle for ushma (`dist/dravya-thermal.cyr`), takes the material that
`khanij_material_to_dravya` made, a `KHANIJ_CONDUCTIVITY_*` and a `KHANIJ_SPECIFIC_HEAT_*`.
