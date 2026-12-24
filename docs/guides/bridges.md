# The bridges

khanij's core needs only the standard library. What it does together with another AGNOS library is a bundle of its own, included after that
library's and khanij's.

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
tag = "2.0.2"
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
tag = "2.0.2"
modules = ["dist/khanij.cyr", "dist/khanij-fluids.cyr"]
```

```cyrius
var brine: KhanijFluid;
var material: PvFluidMaterial;
if (khanij_fluid_brine(0.1, &brine) != KHANIJ_OK) { return 1; }
if (khanij_fluid_material(&brine, &material) != KHANIJ_OK) { return 1; }
```

`khanij_surface_water_config` sets standard gravity, 9.80665 m/s². Darcy, Theis, Shields and the settling of grains are in the core.
