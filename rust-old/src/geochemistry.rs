//! Geochemistry module — major oxide analysis, TAS classification,
//! magmatic differentiation indices, and Rayleigh fractionation.

use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// Molecular weights for molar ratio conversions
// ---------------------------------------------------------------------------
const MW_AL2O3: f64 = 101.961;
const MW_CAO: f64 = 56.077;
const MW_NA2O: f64 = 61.979;
const MW_K2O: f64 = 94.196;
const MW_MGO: f64 = 40.304;
const MW_FEO: f64 = 71.844;
/// FeO equivalent of Fe₂O₃ by mass: 2·M(FeO)/M(Fe₂O₃) = 2·71.844/159.688.
const FE2O3_TO_FEO: f64 = 0.8998;

// ---------------------------------------------------------------------------
// MajorOxides
// ---------------------------------------------------------------------------

/// Major-element oxide analysis of a rock sample (weight-percent).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let ox = MajorOxides {
///     sio2: 49.5, tio2: 1.5, al2o3: 15.5, fe2o3: 2.5,
///     feo: 7.5, mno: 0.17, mgo: 8.0, cao: 11.0,
///     na2o: 2.5, k2o: 0.5, p2o5: 0.2, h2o: 0.5,
/// };
/// assert!(ox.is_valid());
/// assert_eq!(ox.tas_classification(), TasClassification::Basalt);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MajorOxides {
    pub sio2: f64,
    pub tio2: f64,
    pub al2o3: f64,
    pub fe2o3: f64,
    pub feo: f64,
    pub mno: f64,
    pub mgo: f64,
    pub cao: f64,
    pub na2o: f64,
    pub k2o: f64,
    pub p2o5: f64,
    pub h2o: f64,
}

impl MajorOxides {
    /// Sum of all oxide weight-percent values.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let ox = MajorOxides {
    ///     sio2: 49.5, tio2: 1.5, al2o3: 15.5, fe2o3: 2.5,
    ///     feo: 7.5, mno: 0.17, mgo: 8.0, cao: 11.0,
    ///     na2o: 2.5, k2o: 0.5, p2o5: 0.2, h2o: 0.5,
    /// };
    /// assert!((ox.total() - 99.37).abs() < 0.01);
    /// ```
    #[must_use]
    pub fn total(&self) -> f64 {
        self.sio2
            + self.tio2
            + self.al2o3
            + self.fe2o3
            + self.feo
            + self.mno
            + self.mgo
            + self.cao
            + self.na2o
            + self.k2o
            + self.p2o5
            + self.h2o
    }

    /// Returns `true` when the oxide total is within 100 +/- 2 wt%.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let ox = MajorOxides {
    ///     sio2: 49.5, tio2: 1.5, al2o3: 15.5, fe2o3: 2.5,
    ///     feo: 7.5, mno: 0.17, mgo: 8.0, cao: 11.0,
    ///     na2o: 2.5, k2o: 0.5, p2o5: 0.2, h2o: 0.5,
    /// };
    /// assert!(ox.is_valid());
    /// ```
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let t = self.total();
        (98.0..=102.0).contains(&t)
    }

    /// Total alkali content (Na2O + K2O) for TAS classification.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let ox = MajorOxides {
    ///     sio2: 49.5, tio2: 1.5, al2o3: 15.5, fe2o3: 2.5,
    ///     feo: 7.5, mno: 0.17, mgo: 8.0, cao: 11.0,
    ///     na2o: 2.5, k2o: 0.5, p2o5: 0.2, h2o: 0.5,
    /// };
    /// assert!((ox.total_alkali() - 3.0).abs() < 1e-10);
    /// ```
    #[must_use]
    pub fn total_alkali(&self) -> f64 {
        self.na2o + self.k2o
    }

    /// Classify this analysis on the Total Alkali-Silica diagram.
    ///
    /// Le Bas et al. (1986) plot analyses recalculated to 100 % on a
    /// volatile-free basis, so SiO₂ and Na₂O + K₂O are scaled by
    /// 100 / (total − H₂O) first (unscaled if that sum is not positive).
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let ox = MajorOxides {
    ///     sio2: 73.0, tio2: 0.2, al2o3: 13.5, fe2o3: 0.8,
    ///     feo: 1.0, mno: 0.05, mgo: 0.3, cao: 1.2,
    ///     na2o: 3.5, k2o: 5.0, p2o5: 0.05, h2o: 0.5,
    /// };
    /// assert_eq!(ox.tas_classification(), TasClassification::Rhyolite);
    /// ```
    #[must_use]
    pub fn tas_classification(&self) -> TasClassification {
        let anhydrous = self.total() - self.h2o;
        let scale = if anhydrous > 0.0 && anhydrous.is_finite() {
            100.0 / anhydrous
        } else {
            1.0
        };
        classify_tas(self.sio2 * scale, self.total_alkali() * scale)
    }

    /// Mg-number computed from FeO and MgO of this analysis.
    ///
    /// Uses `feo` as the ferrous iron only; for analyses that report all
    /// iron as Fe₂O₃ (or split it unreliably) use
    /// [`MajorOxides::mg_number_total_iron`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let ox = MajorOxides {
    ///     sio2: 49.5, tio2: 1.5, al2o3: 15.5, fe2o3: 2.5,
    ///     feo: 7.5, mno: 0.17, mgo: 8.0, cao: 11.0,
    ///     na2o: 2.5, k2o: 0.5, p2o5: 0.2, h2o: 0.5,
    /// };
    /// let mg = ox.mg_number();
    /// assert!(mg > 0.5 && mg < 0.8);
    /// ```
    #[must_use]
    pub fn mg_number(&self) -> f64 {
        mg_number(self.feo, self.mgo)
    }

    /// Mg-number with all iron as FeO: FeOᵀ = FeO + 0.8998·Fe₂O₃.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let ox = MajorOxides {
    ///     sio2: 49.5, tio2: 1.5, al2o3: 15.5, fe2o3: 11.1,
    ///     feo: 0.0, mno: 0.17, mgo: 8.0, cao: 11.0,
    ///     na2o: 2.5, k2o: 0.5, p2o5: 0.2, h2o: 0.5,
    /// };
    /// assert_eq!(ox.mg_number(), 1.0); // no FeO reported
    /// let mg = ox.mg_number_total_iron();
    /// assert!(mg > 0.5 && mg < 0.65);
    /// ```
    #[must_use]
    pub fn mg_number_total_iron(&self) -> f64 {
        mg_number(self.feo + FE2O3_TO_FEO * self.fe2o3, self.mgo)
    }

    /// Shand's alumina-saturation class of this analysis (see
    /// [`classify_shand`]).
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let comendite = MajorOxides {
    ///     sio2: 72.0, tio2: 0.2, al2o3: 10.0, fe2o3: 2.0,
    ///     feo: 2.0, mno: 0.1, mgo: 0.1, cao: 0.3,
    ///     na2o: 5.5, k2o: 4.5, p2o5: 0.02, h2o: 0.5,
    /// };
    /// assert_eq!(comendite.shand_classification(), AsiClassification::Peralkaline);
    /// ```
    #[must_use]
    pub fn shand_classification(&self) -> AsiClassification {
        classify_shand(self.al2o3, self.cao, self.na2o, self.k2o)
    }

    /// Alumina saturation index for this analysis.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let ox = MajorOxides {
    ///     sio2: 73.0, tio2: 0.2, al2o3: 13.5, fe2o3: 0.8,
    ///     feo: 1.0, mno: 0.05, mgo: 0.3, cao: 1.2,
    ///     na2o: 3.5, k2o: 5.0, p2o5: 0.05, h2o: 0.5,
    /// };
    /// let asi = ox.asi();
    /// assert!(asi > 0.0);
    /// ```
    #[must_use]
    pub fn asi(&self) -> f64 {
        alumina_saturation_index(self.al2o3, self.cao, self.na2o, self.k2o)
    }
}

// ---------------------------------------------------------------------------
// TAS Classification
// ---------------------------------------------------------------------------

/// Rock classification on the Total Alkali-Silica (TAS) diagram
/// (Le Bas et al., 1986).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let cls = classify_tas(50.0, 3.0);
/// assert_eq!(cls, TasClassification::Basalt);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TasClassification {
    Picrite,
    Picrobasalt,
    Basalt,
    BasalticAndesite,
    Andesite,
    Dacite,
    Rhyolite,
    Trachybasalt,
    BasalticTrachyandesite,
    Trachyandesite,
    Trachyte,
    Phonolite,
    Tephrite,
    Phonotephrite,
    Tephriphonolite,
    Foidite,
}

/// TAS field polygons, (SiO₂, Na₂O + K₂O) in wt%, after Le Bas et al. (1986)
/// / Le Maitre (2002), vertices as in pyrolite's TAS model. Basalt merges
/// pyrolite's alkalic/subalkalic halves and Trachyte its trachyte /
/// trachydacite halves (Le Bas separates those by the norm, not the
/// diagram). The open-ended fields are closed at 35 and 87.5 wt% SiO₂ and
/// 18 wt% alkalis.
const TAS_FIELDS: &[(TasClassification, &[(f64, f64)])] = &[
    (
        TasClassification::Picrobasalt,
        &[(41.0, 3.0), (45.0, 3.0), (45.0, 0.0), (41.0, 0.0)],
    ),
    (
        TasClassification::Basalt,
        &[(45.0, 0.0), (45.0, 5.0), (52.0, 5.0), (52.0, 0.0)],
    ),
    (
        TasClassification::BasalticAndesite,
        &[(52.0, 0.0), (52.0, 5.0), (57.0, 5.9), (57.0, 0.0)],
    ),
    (
        TasClassification::Andesite,
        &[(57.0, 0.0), (57.0, 5.9), (63.0, 7.0), (63.0, 0.0)],
    ),
    (
        TasClassification::Dacite,
        &[(63.0, 0.0), (63.0, 7.0), (69.0, 8.0), (77.3, 0.0)],
    ),
    (
        TasClassification::Rhyolite,
        &[
            (69.0, 8.0),
            (71.8, 13.5),
            (85.9, 6.8),
            (87.5, 4.7),
            (77.3, 0.0),
        ],
    ),
    (
        TasClassification::Trachybasalt,
        &[(45.0, 5.0), (49.4, 7.3), (52.0, 5.0)],
    ),
    (
        TasClassification::BasalticTrachyandesite,
        &[(49.4, 7.3), (53.0, 9.3), (57.0, 5.9), (52.0, 5.0)],
    ),
    (
        TasClassification::Trachyandesite,
        &[
            (53.0, 9.3),
            (57.6, 11.7),
            (61.0, 8.6),
            (63.0, 7.0),
            (57.0, 5.9),
        ],
    ),
    (
        TasClassification::Trachyte,
        &[
            (57.6, 11.7),
            (61.0, 13.5),
            (63.0, 16.2),
            (71.8, 13.5),
            (69.0, 8.0),
            (63.0, 7.0),
            (61.0, 8.6),
        ],
    ),
    (
        TasClassification::Tephrite,
        &[
            (41.0, 3.0),
            (41.0, 7.0),
            (45.0, 9.4),
            (49.4, 7.3),
            (45.0, 5.0),
            (45.0, 3.0),
        ],
    ),
    (
        TasClassification::Phonotephrite,
        &[(45.0, 9.4), (48.4, 11.5), (53.0, 9.3), (49.4, 7.3)],
    ),
    (
        TasClassification::Tephriphonolite,
        &[(48.4, 11.5), (52.5, 14.0), (57.6, 11.7), (53.0, 9.3)],
    ),
    (
        TasClassification::Phonolite,
        &[
            (52.5, 14.0),
            (52.5, 18.0),
            (57.0, 18.0),
            (63.0, 16.2),
            (61.0, 13.5),
            (57.6, 11.7),
        ],
    ),
    (
        TasClassification::Foidite,
        &[
            (35.0, 9.0),
            (37.0, 14.0),
            (52.5, 18.0),
            (52.5, 14.0),
            (48.4, 11.5),
            (45.0, 9.4),
            (41.0, 7.0),
            (41.0, 3.0),
            (37.0, 3.0),
        ],
    ),
];

/// Even-odd ray-casting point-in-polygon test.
fn point_in_polygon(x: f64, y: f64, poly: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Squared distance from a point to a polygon's boundary.
fn polygon_distance_sq(x: f64, y: f64, poly: &[(f64, f64)]) -> f64 {
    let mut best = f64::INFINITY;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (ax, ay) = poly[j];
        let (bx, by) = poly[i];
        let (dx, dy) = (bx - ax, by - ay);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 {
            (((x - ax) * dx + (y - ay) * dy) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (px, py) = (ax + t * dx - x, ay + t * dy - y);
        best = best.min(px * px + py * py);
        j = i;
    }
    best
}

/// Classify a volcanic rock on the Total Alkali-Silica diagram, or `None`
/// if the point lies outside every field (or either value is NaN).
///
/// Same fields as [`classify_tas`], without its fallback for points off the
/// diagram.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(try_classify_tas(50.0, 3.0), Some(TasClassification::Basalt));
/// assert_eq!(try_classify_tas(30.0, 1.0), None);
/// assert_eq!(try_classify_tas(f64::NAN, 5.0), None);
/// ```
#[must_use]
pub fn try_classify_tas(sio2: f64, total_alkali: f64) -> Option<TasClassification> {
    TAS_FIELDS
        .iter()
        .find(|(_, poly)| point_in_polygon(sio2, total_alkali, poly))
        .map(|&(class, _)| class)
}

/// Classify a volcanic rock on the Total Alkali-Silica diagram (Le Bas et
/// al. 1986).
///
/// Uses the Le Bas field polygons (vertices as in Le Maitre 2002 /
/// pyrolite). `Tephrite` stands for the tephrite/basanite field and
/// `Trachyte` for trachyte/trachydacite: Le Bas splits each by the CIPW
/// norm (basanite: olivine > 10 %; trachydacite: quartz > 20 %), which
/// alkalis and silica alone cannot do. Analyses should be recalculated to
/// 100 % volatile-free first ([`MajorOxides::tas_classification`] does).
///
/// Points off the diagram are assigned as follows: SiO₂ < 41 wt% with
/// alkalis < 3 wt% (ultramafic, below the diagram) is `Picrite`; any other
/// point outside every field goes to the nearest field. NaN input gives an
/// unspecified class; use [`try_classify_tas`] to detect it.
///
/// * `sio2` -- SiO2 in weight-percent
/// * `total_alkali` -- Na2O + K2O in weight-percent
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(classify_tas(50.0, 3.0), TasClassification::Basalt);
/// assert_eq!(classify_tas(73.0, 8.5), TasClassification::Rhyolite);
/// assert_eq!(classify_tas(58.0, 4.0), TasClassification::Andesite);
/// // The dacite/rhyolite boundary slopes from (69, 8) to (77.3, 0)
/// assert_eq!(classify_tas(72.0, 2.0), TasClassification::Dacite);
/// assert_eq!(classify_tas(60.0, 7.0), TasClassification::Trachyandesite);
/// ```
#[must_use]
pub fn classify_tas(sio2: f64, total_alkali: f64) -> TasClassification {
    if let Some(class) = try_classify_tas(sio2, total_alkali) {
        return class;
    }
    if sio2 < 41.0 && total_alkali < 3.0 {
        return TasClassification::Picrite;
    }
    let mut best = (f64::INFINITY, TasClassification::Foidite);
    for &(class, poly) in TAS_FIELDS {
        let d = polygon_distance_sq(sio2, total_alkali, poly);
        if d < best.0 {
            best = (d, class);
        }
    }
    best.1
}

// ---------------------------------------------------------------------------
// Mg-number
// ---------------------------------------------------------------------------

/// Mg-number (Mg#) -- molar MgO / (MgO + FeO).
///
/// A high Mg# (~0.7-0.8) indicates primitive, undifferentiated magma;
/// lower values indicate more evolved compositions.
///
/// Returns 0.0 when both `feo` and `mgo` are zero.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mg = mg_number(7.5, 8.0);
/// assert!(mg > 0.5 && mg < 0.8);
/// assert_eq!(mg_number(0.0, 0.0), 0.0);
/// ```
#[must_use]
pub fn mg_number(feo: f64, mgo: f64) -> f64 {
    let mgo_mol = mgo / MW_MGO;
    let feo_mol = feo / MW_FEO;
    let denom = mgo_mol + feo_mol;
    if denom <= 0.0 {
        return 0.0;
    }
    mgo_mol / denom
}

// ---------------------------------------------------------------------------
// Alumina Saturation Index
// ---------------------------------------------------------------------------

/// Alumina Saturation Index (ASI) = Al2O3 / (CaO + Na2O + K2O) in molar
/// proportions (Shand, 1943).
///
/// * ASI > 1 -- peraluminous
/// * ASI < 1 -- metaluminous, or peralkaline when also Na+K > Al (see
///   [`classify_shand`])
///
/// Returns `f64::INFINITY` when the denominator is zero.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let asi = alumina_saturation_index(16.0, 1.0, 3.0, 4.0);
/// assert!(asi > 1.0); // peraluminous
/// ```
#[must_use]
pub fn alumina_saturation_index(al2o3: f64, cao: f64, na2o: f64, k2o: f64) -> f64 {
    let al_mol = al2o3 / MW_AL2O3;
    let denom = (cao / MW_CAO) + (na2o / MW_NA2O) + (k2o / MW_K2O);
    if denom <= 0.0 {
        return f64::INFINITY;
    }
    al_mol / denom
}

// ---------------------------------------------------------------------------
// ASI Classification
// ---------------------------------------------------------------------------

/// Alumina saturation classification (Shand, 1943).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(classify_asi(1.5), AsiClassification::Peraluminous);
/// assert_eq!(classify_asi(0.8), AsiClassification::Metaluminous);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum AsiClassification {
    Peraluminous,
    Metaluminous,
    Peralkaline,
}

/// Classify a rock by its Alumina Saturation Index alone.
///
/// * ASI > 1.0 -- `Peraluminous`
/// * ASI ≤ 1.0 -- `Metaluminous`
///
/// Shand's peralkaline class is defined by molar Al₂O₃ < Na₂O + K₂O
/// (A/NK < 1), which the ASI (A/CNK) cannot decide: a Ca-rich basalt can
/// have ASI 0.35 and be metaluminous while a comendite at ASI 0.69 is
/// peralkaline. This function therefore never returns `Peralkaline`; use
/// [`classify_shand`] with the oxides.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(classify_asi(1.5), AsiClassification::Peraluminous);
/// assert_eq!(classify_asi(0.8), AsiClassification::Metaluminous);
/// assert_eq!(classify_asi(0.3), AsiClassification::Metaluminous);
/// ```
#[must_use]
pub fn classify_asi(asi: f64) -> AsiClassification {
    if asi > 1.0 {
        AsiClassification::Peraluminous
    } else {
        AsiClassification::Metaluminous
    }
}

/// Alkalinity index A/NK = molar Al₂O₃ / (Na₂O + K₂O); below 1 the rock is
/// peralkaline. Returns `f64::INFINITY` when Na₂O + K₂O is zero.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let a_nk = alkalinity_index(10.0, 5.5, 4.5);
/// assert!((a_nk - 0.718).abs() < 0.001); // peralkaline
/// ```
#[must_use]
pub fn alkalinity_index(al2o3: f64, na2o: f64, k2o: f64) -> f64 {
    let denom = na2o / MW_NA2O + k2o / MW_K2O;
    if denom <= 0.0 {
        return f64::INFINITY;
    }
    (al2o3 / MW_AL2O3) / denom
}

/// Shand (1943) alumina-saturation classes from oxide weight percents:
///
/// * A/CNK > 1 -- `Peraluminous`
/// * A/NK < 1 -- `Peralkaline`
/// * otherwise -- `Metaluminous` (A/NK ≥ 1 ≥ A/CNK)
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// // Comendite: ASI 0.69, A/NK 0.72
/// assert_eq!(classify_shand(10.0, 0.3, 5.5, 4.5), AsiClassification::Peralkaline);
/// // Ca-rich mafic rock: ASI 0.35, A/NK 3.05
/// assert_eq!(classify_shand(10.0, 14.0, 1.8, 0.3), AsiClassification::Metaluminous);
/// assert_eq!(classify_shand(16.0, 1.0, 3.0, 4.0), AsiClassification::Peraluminous);
/// ```
#[must_use]
pub fn classify_shand(al2o3: f64, cao: f64, na2o: f64, k2o: f64) -> AsiClassification {
    if alumina_saturation_index(al2o3, cao, na2o, k2o) > 1.0 {
        AsiClassification::Peraluminous
    } else if alkalinity_index(al2o3, na2o, k2o) < 1.0 {
        AsiClassification::Peralkaline
    } else {
        AsiClassification::Metaluminous
    }
}

// ---------------------------------------------------------------------------
// Rayleigh Fractionation
// ---------------------------------------------------------------------------

/// Rayleigh fractional crystallization: C_l = C_0 * F^(D - 1).
///
/// * `c0` -- initial concentration of element in the melt
/// * `f_remaining` -- fraction of melt remaining (0 < F <= 1)
/// * `partition_coeff` -- bulk partition coefficient D
///
/// Returns the concentration of the element in the remaining liquid.
///
/// Returns `None` if `f_remaining` is not in (0, 1].
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// // Incompatible element (D < 1) enriches in melt
/// let c = fractional_crystallization(100.0, 0.5, 0.1).unwrap();
/// assert!(c > 100.0);
/// // No crystallization => unchanged
/// let c2 = fractional_crystallization(42.0, 1.0, 3.0).unwrap();
/// assert!((c2 - 42.0).abs() < 1e-10);
/// // Invalid f_remaining returns None
/// assert!(fractional_crystallization(100.0, 0.0, 1.0).is_none());
/// ```
#[must_use]
pub fn fractional_crystallization(c0: f64, f_remaining: f64, partition_coeff: f64) -> Option<f64> {
    if !(f_remaining > 0.0 && f_remaining <= 1.0) {
        return None;
    }
    Some(c0 * f_remaining.powf(partition_coeff - 1.0))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() < eps
    }

    /// Helper: a "typical basalt" oxide analysis.
    fn basalt_oxides() -> MajorOxides {
        MajorOxides {
            sio2: 49.5,
            tio2: 1.5,
            al2o3: 15.5,
            fe2o3: 2.5,
            feo: 7.5,
            mno: 0.17,
            mgo: 8.0,
            cao: 11.0,
            na2o: 2.5,
            k2o: 0.5,
            p2o5: 0.2,
            h2o: 0.5,
        }
    }

    /// Helper: a "typical rhyolite" oxide analysis.
    fn rhyolite_oxides() -> MajorOxides {
        MajorOxides {
            sio2: 73.0,
            tio2: 0.2,
            al2o3: 13.5,
            fe2o3: 0.8,
            feo: 1.0,
            mno: 0.05,
            mgo: 0.3,
            cao: 1.2,
            na2o: 3.5,
            k2o: 5.0,
            p2o5: 0.05,
            h2o: 0.5,
        }
    }

    // -- Oxide total & validity --

    #[test]
    fn oxide_total_basalt() {
        let ox = basalt_oxides();
        let t = ox.total();
        assert!(approx_eq(t, 99.37, 0.01), "total = {t}");
    }

    #[test]
    fn oxide_is_valid_basalt() {
        assert!(basalt_oxides().is_valid());
    }

    #[test]
    fn oxide_invalid_low_total() {
        let mut ox = basalt_oxides();
        ox.sio2 = 30.0; // artificially low
        assert!(!ox.is_valid());
    }

    #[test]
    fn oxide_invalid_high_total() {
        let mut ox = basalt_oxides();
        ox.sio2 = 80.0; // way too high
        assert!(!ox.is_valid());
    }

    // -- TAS classification --

    #[test]
    fn tas_basalt() {
        // ~50% SiO2, ~3% total alkali => basalt
        assert_eq!(classify_tas(50.0, 3.0), TasClassification::Basalt);
    }

    #[test]
    fn tas_basalt_from_struct() {
        assert_eq!(
            basalt_oxides().tas_classification(),
            TasClassification::Basalt
        );
    }

    #[test]
    fn tas_rhyolite() {
        // ~73% SiO2, ~8.5% total alkali => rhyolite
        assert_eq!(classify_tas(73.0, 8.5), TasClassification::Rhyolite);
    }

    #[test]
    fn tas_rhyolite_from_struct() {
        assert_eq!(
            rhyolite_oxides().tas_classification(),
            TasClassification::Rhyolite
        );
    }

    #[test]
    fn tas_andesite() {
        assert_eq!(classify_tas(58.0, 4.0), TasClassification::Andesite);
    }

    #[test]
    fn tas_dacite() {
        assert_eq!(classify_tas(66.0, 5.0), TasClassification::Dacite);
    }

    // -- Mg-number --

    #[test]
    fn mg_number_primitive_basalt() {
        // Primitive mantle-derived basalt: ~8% MgO, ~7.5% FeO => Mg# ~0.66
        let mg = mg_number(7.5, 8.0);
        assert!(mg > 0.5 && mg < 0.8, "Mg# = {mg}");
    }

    #[test]
    fn mg_number_zero_inputs() {
        assert_eq!(mg_number(0.0, 0.0), 0.0);
    }

    // -- ASI --

    #[test]
    fn asi_peraluminous_granite() {
        // S-type granite: high Al2O3 relative to CaO+Na2O+K2O
        let asi = alumina_saturation_index(16.0, 1.0, 3.0, 4.0);
        assert!(asi > 1.0, "ASI = {asi}");
        assert_eq!(classify_asi(asi), AsiClassification::Peraluminous);
    }

    #[test]
    fn asi_metaluminous() {
        let asi = alumina_saturation_index(14.0, 5.0, 3.5, 4.5);
        assert!((0.5..1.0).contains(&asi), "ASI = {asi}");
        assert_eq!(classify_asi(asi), AsiClassification::Metaluminous);
    }

    // -- Rayleigh fractionation --

    #[test]
    fn rayleigh_compatible_element() {
        let c = fractional_crystallization(100.0, 0.5, 2.0).unwrap();
        assert!(c < 100.0, "C_l = {c}");
    }

    #[test]
    fn rayleigh_incompatible_element() {
        let c = fractional_crystallization(100.0, 0.5, 0.1).unwrap();
        assert!(c > 100.0, "C_l = {c}");
    }

    #[test]
    fn rayleigh_no_crystallization() {
        let c = fractional_crystallization(42.0, 1.0, 3.0).unwrap();
        assert!(approx_eq(c, 42.0, 1e-10));
    }

    #[test]
    fn rayleigh_d_equals_one() {
        let c = fractional_crystallization(100.0, 0.3, 1.0).unwrap();
        assert!(approx_eq(c, 100.0, 1e-10));
    }

    #[test]
    fn rayleigh_zero_f_returns_none() {
        assert!(fractional_crystallization(100.0, 0.0, 1.0).is_none());
    }

    // -- Serde round-trip --

    #[test]
    fn serde_major_oxides_round_trip() {
        let ox = basalt_oxides();
        let json = serde_json::to_string(&ox).unwrap();
        let deser: MajorOxides = serde_json::from_str(&json).unwrap();
        assert!(approx_eq(ox.total(), deser.total(), 1e-10));
    }

    #[test]
    fn serde_tas_round_trip() {
        let cls = TasClassification::Basalt;
        let json = serde_json::to_string(&cls).unwrap();
        let deser: TasClassification = serde_json::from_str(&json).unwrap();
        assert_eq!(cls, deser);
    }

    /// Points inside each Le Bas field, well away from its edges (several
    /// of these were misclassified by the 1.1.0 rectangle grid).
    #[test]
    fn tas_le_bas_field_interiors() {
        use TasClassification::*;
        for (sio2, alk, class) in [
            (43.0, 1.5, Picrobasalt),
            (48.0, 2.5, Basalt),
            (54.5, 2.5, BasalticAndesite),
            (60.0, 3.0, Andesite),
            (66.0, 3.0, Dacite),
            (72.0, 2.0, Dacite),
            (75.0, 6.0, Rhyolite),
            (49.0, 6.0, Trachybasalt),
            (53.0, 7.0, BasalticTrachyandesite),
            (55.0, 6.0, BasalticTrachyandesite),
            (55.0, 4.0, BasalticAndesite),
            (57.0, 8.5, Trachyandesite),
            (60.0, 7.0, Trachyandesite),
            (63.0, 11.0, Trachyte),
            (66.0, 10.0, Trachyte),
            (60.0, 10.5, Trachyte),
            (44.0, 6.0, Tephrite),
            (48.0, 9.0, Phonotephrite),
            (50.0, 8.0, Phonotephrite),
            (52.0, 11.5, Tephriphonolite),
            (55.0, 11.5, Tephriphonolite),
            (57.0, 14.0, Phonolite),
            (43.0, 9.5, Foidite),
            (40.0, 10.0, Foidite),
        ] {
            assert_eq!(classify_tas(sio2, alk), class, "({sio2}, {alk})");
            assert_eq!(try_classify_tas(sio2, alk), Some(class), "({sio2}, {alk})");
        }
    }

    #[test]
    fn tas_fields_do_not_overlap() {
        // Sample a grid; each interior point (off the shared edges) must fall
        // in at most one polygon.
        let mut x = 35.05;
        while x < 87.5 {
            let mut y = 0.05;
            while y < 18.0 {
                let hits = TAS_FIELDS
                    .iter()
                    .filter(|(_, p)| point_in_polygon(x, y, p))
                    .count();
                assert!(hits <= 1, "({x}, {y}) in {hits} fields");
                y += 0.1;
            }
            x += 0.1;
        }
    }

    #[test]
    fn tas_off_diagram_fallbacks() {
        assert_eq!(classify_tas(38.0, 1.0), TasClassification::Picrite);
        assert_eq!(classify_tas(38.0, 3.5), TasClassification::Foidite);
        assert_eq!(classify_tas(55.0, 20.0), TasClassification::Phonolite);
        assert_eq!(classify_tas(90.0, 1.0), TasClassification::Rhyolite);
        assert_eq!(try_classify_tas(38.0, 1.0), None);
    }

    #[test]
    fn tas_uses_volatile_free_basis() {
        // 50.0 wt% SiO₂ with 4 % H₂O: anhydrous SiO₂ = 52.2 → basaltic andesite
        let ox = MajorOxides {
            sio2: 50.0,
            tio2: 1.0,
            al2o3: 16.0,
            fe2o3: 2.0,
            feo: 7.0,
            mno: 0.2,
            mgo: 6.0,
            cao: 9.8,
            na2o: 3.0,
            k2o: 1.0,
            p2o5: 0.0,
            h2o: 4.0,
        };
        assert_eq!(
            classify_tas(ox.sio2, ox.total_alkali()),
            TasClassification::Basalt
        );
        assert_eq!(ox.tas_classification(), TasClassification::BasalticAndesite);
    }

    #[test]
    fn shand_needs_a_nk() {
        assert_eq!(
            classify_shand(10.0, 0.3, 5.5, 4.5),
            AsiClassification::Peralkaline
        );
        assert_eq!(
            classify_shand(10.0, 14.0, 1.8, 0.3),
            AsiClassification::Metaluminous
        );
        // ASI alone never claims peralkaline
        assert_eq!(classify_asi(0.348), AsiClassification::Metaluminous);
    }

    #[test]
    fn fractional_crystallization_rejects_nan() {
        assert!(fractional_crystallization(100.0, f64::NAN, 0.5).is_none());
    }

    #[test]
    fn geochem_serde_roundtrip() {
        for c in [
            TasClassification::Basalt,
            TasClassification::Foidite,
            TasClassification::Picrite,
        ] {
            let back: TasClassification =
                serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
            assert_eq!(c, back);
        }
        for c in [
            AsiClassification::Peraluminous,
            AsiClassification::Metaluminous,
            AsiClassification::Peralkaline,
        ] {
            let back: AsiClassification =
                serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
            assert_eq!(c, back);
        }
    }
}
