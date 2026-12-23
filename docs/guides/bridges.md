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
tag = "2.0.0"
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

It has the energies and entropies of formation, reactions and their equilibrium temperature, the stabler of two phases, a mineral as a kimiya
molecule, lattice energies and ionic radii. Molar masses need no bridge.

## Fluids, on pravash

```toml
[deps.pravash]
git = "https://github.com/MacCracken/pravash.git"
tag = "2.0.1"
modules = ["dist/pravash.cyr"]

[deps.khanij]
git = "https://github.com/MacCracken/khanij.git"
tag = "2.0.0"
modules = ["dist/khanij.cyr", "dist/khanij-fluids.cyr"]
```

```cyrius
var brine: KhanijFluid;
var material: PvFluidMaterial;
if (khanij_fluid_brine(0.1, &brine) != KHANIJ_OK) { return 1; }
if (khanij_fluid_material(&brine, &material) != KHANIJ_OK) { return 1; }
```

Darcy, Theis, Shields and the settling of grains are in the core.
