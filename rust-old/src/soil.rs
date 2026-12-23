use serde::{Deserialize, Serialize};

/// Soil texture classification (USDA).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let comp = SoilComposition::new(0.40, 0.40, 0.20).unwrap();
/// assert_eq!(comp.texture(), SoilTexture::Loam);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SoilTexture {
    Sand,
    LoamySand,
    SandyLoam,
    Loam,
    SiltLoam,
    Silt,
    SandyClayLoam,
    ClayLoam,
    SiltyClayLoam,
    SandyClay,
    SiltyClay,
    Clay,
}

/// Soil composition by particle size fractions (sum to 1.0).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let comp = SoilComposition::new(0.40, 0.40, 0.20).unwrap();
/// assert_eq!(comp.texture(), SoilTexture::Loam);
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(try_from = "SoilCompositionRaw")]
pub struct SoilComposition {
    pub sand: f64, // > 0.05mm
    pub silt: f64, // 0.002-0.05mm
    pub clay: f64, // < 0.002mm
}

/// Unvalidated wire form of [`SoilComposition`]; deserialization goes
/// through [`SoilComposition::new`].
#[derive(Deserialize)]
#[serde(rename = "SoilComposition")]
struct SoilCompositionRaw {
    sand: f64,
    silt: f64,
    clay: f64,
}

impl TryFrom<SoilCompositionRaw> for SoilComposition {
    type Error = crate::KhanijError;

    fn try_from(raw: SoilCompositionRaw) -> Result<Self, Self::Error> {
        Self::new(raw.sand, raw.silt, raw.clay).ok_or_else(|| {
            crate::KhanijError::InvalidComposition(format!(
                "sand {}, silt {}, clay {} must be non-negative and sum to 1 (±0.01)",
                raw.sand, raw.silt, raw.clay
            ))
        })
    }
}

impl SoilComposition {
    /// Create a composition from sand, silt and clay fractions.
    ///
    /// Returns `None` unless every fraction is finite and non-negative and
    /// they sum to 1 within ±0.01. Deserialization applies the same check.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// assert!(SoilComposition::new(0.40, 0.40, 0.20).is_some());
    /// assert!(SoilComposition::new(0.5, 0.5, 0.5).is_none()); // sum != 1
    /// assert!(SoilComposition::new(f64::NAN, 0.4, 0.2).is_none());
    /// ```
    #[must_use]
    pub fn new(sand: f64, silt: f64, clay: f64) -> Option<Self> {
        let valid = |x: f64| x.is_finite() && x >= 0.0;
        if !(valid(sand) && valid(silt) && valid(clay)) {
            return None;
        }
        if (sand + silt + clay - 1.0).abs() > 0.01 {
            return None;
        }
        Some(Self { sand, silt, clay })
    }

    /// Classify soil texture from composition using the USDA soil texture triangle.
    ///
    /// Uses the USDA-NRCS class definitions (Soil Survey Manual, USDA
    /// Handbook 18), with sand, silt and clay in percent:
    ///
    /// | Class | Definition |
    /// |-------|------------|
    /// | Sand | silt + 1.5·clay < 15 |
    /// | Loamy sand | silt + 1.5·clay ≥ 15 and silt + 2·clay < 30 |
    /// | Sandy loam | clay 7–20, sand > 52, silt + 2·clay ≥ 30; or clay < 7, silt < 50, silt + 2·clay ≥ 30 |
    /// | Loam | clay 7–27, silt 28–50, sand ≤ 52 |
    /// | Silt loam | silt ≥ 50 and clay 12–27; or silt 50–80 and clay < 12 |
    /// | Silt | silt ≥ 80, clay < 12 |
    /// | Sandy clay loam | clay 20–35, silt < 28, sand > 45 |
    /// | Clay loam | clay 27–40, sand 20–45 |
    /// | Silty clay loam | clay 27–40, sand ≤ 20 |
    /// | Sandy clay | clay ≥ 35, sand > 45 |
    /// | Silty clay | clay ≥ 40, silt ≥ 40 |
    /// | Clay | clay ≥ 40, sand ≤ 45, silt < 40 |
    ///
    /// Fractions are expressed as 0.0–1.0.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let comp = SoilComposition::new(0.90, 0.05, 0.05).unwrap();
    /// assert_eq!(comp.texture(), SoilTexture::Sand);
    /// let comp = SoilComposition::new(0.55, 0.08, 0.37).unwrap();
    /// assert_eq!(comp.texture(), SoilTexture::SandyClay);
    /// ```
    #[must_use]
    pub fn texture(&self) -> SoilTexture {
        let sand = self.sand * 100.0;
        let silt = self.silt * 100.0;
        let clay = self.clay * 100.0;

        if clay >= 40.0 && silt >= 40.0 {
            SoilTexture::SiltyClay
        } else if clay >= 35.0 && sand > 45.0 {
            SoilTexture::SandyClay
        } else if clay >= 40.0 {
            SoilTexture::Clay
        } else if clay >= 27.0 && sand <= 20.0 {
            SoilTexture::SiltyClayLoam
        } else if clay >= 27.0 && sand <= 45.0 {
            SoilTexture::ClayLoam
        } else if clay >= 20.0 && silt < 28.0 && sand > 45.0 {
            SoilTexture::SandyClayLoam
        } else if silt + 1.5 * clay < 15.0 {
            SoilTexture::Sand
        } else if silt + 2.0 * clay < 30.0 {
            SoilTexture::LoamySand
        } else if silt >= 80.0 && clay < 12.0 {
            SoilTexture::Silt
        } else if silt >= 50.0 {
            SoilTexture::SiltLoam
        } else if (clay >= 7.0 && sand > 52.0) || clay < 7.0 {
            SoilTexture::SandyLoam
        } else {
            SoilTexture::Loam
        }
    }
}

// ---------------------------------------------------------------------------
// USDA Soil Taxonomy — Orders
// ---------------------------------------------------------------------------

/// USDA Soil Taxonomy order -- the 12 top-level soil classifications.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(SoilOrder::ALL.len(), 12);
/// assert_eq!(SoilOrder::Mollisol.fertility(), SoilFertility::High);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SoilOrder {
    /// Soils with subsurface clay accumulation and moderate-high base saturation.
    Alfisol,
    /// Soils formed in volcanic ash with high water-holding capacity.
    Andisol,
    /// Dry soils of arid regions with accumulations of salts or carbonates.
    Aridisol,
    /// Young soils with little profile development (recently deposited).
    Entisol,
    /// Soils with permafrost within 2m of the surface.
    Gelisol,
    /// Organic soils (peat/muck) with >20% organic matter.
    Histosol,
    /// Young soils with beginning horizon development.
    Inceptisol,
    /// Dark, fertile prairie/grassland soils with thick organic-rich A horizon.
    Mollisol,
    /// Highly weathered tropical soils dominated by iron/aluminium oxides.
    Oxisol,
    /// Acidic forest soils with a subsurface accumulation of humus and Al/Fe.
    Spodosol,
    /// Highly weathered soils with low base saturation and clay accumulation.
    Ultisol,
    /// Clay-rich soils that shrink and swell with moisture changes.
    Vertisol,
}

impl SoilOrder {
    /// All 12 soil orders.
    pub const ALL: &'static [SoilOrder] = &[
        Self::Alfisol,
        Self::Andisol,
        Self::Aridisol,
        Self::Entisol,
        Self::Gelisol,
        Self::Histosol,
        Self::Inceptisol,
        Self::Mollisol,
        Self::Oxisol,
        Self::Spodosol,
        Self::Ultisol,
        Self::Vertisol,
    ];

    /// Typical climate/environment for this soil order.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let env = SoilOrder::Mollisol.typical_environment();
    /// assert_eq!(env, "grasslands/prairies");
    /// ```
    #[must_use]
    pub fn typical_environment(&self) -> &'static str {
        match self {
            Self::Alfisol => "temperate deciduous forest",
            Self::Andisol => "volcanic regions",
            Self::Aridisol => "arid/semi-arid deserts",
            Self::Entisol => "recent deposits (floodplains, dunes)",
            Self::Gelisol => "permafrost regions (tundra)",
            Self::Histosol => "wetlands (bogs, marshes)",
            Self::Inceptisol => "young landscapes (mountains, river terraces)",
            Self::Mollisol => "grasslands/prairies",
            Self::Oxisol => "tropical rainforest",
            Self::Spodosol => "coniferous forest (boreal/cool humid)",
            Self::Ultisol => "subtropical humid forest",
            Self::Vertisol => "seasonal wet-dry climates",
        }
    }

    /// Typical fertility level.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// assert_eq!(SoilOrder::Oxisol.fertility(), SoilFertility::VeryLow);
    /// ```
    #[must_use]
    pub fn fertility(&self) -> SoilFertility {
        match self {
            Self::Mollisol | Self::Alfisol | Self::Andisol => SoilFertility::High,
            Self::Vertisol | Self::Inceptisol | Self::Entisol => SoilFertility::Moderate,
            Self::Histosol | Self::Aridisol | Self::Gelisol => SoilFertility::Low,
            Self::Ultisol | Self::Spodosol | Self::Oxisol => SoilFertility::VeryLow,
        }
    }
}

/// Soil fertility classification.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert!(SoilFertility::High > SoilFertility::VeryLow);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SoilFertility {
    VeryLow,
    Low,
    Moderate,
    High,
}

// ---------------------------------------------------------------------------
// Soil Horizons
// ---------------------------------------------------------------------------

/// Master soil horizon designation.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let ht = HorizonType::A;
/// assert_eq!(ht, HorizonType::A);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum HorizonType {
    /// Organic layer (decomposing plant material on surface).
    O,
    /// Topsoil — mineral horizon with organic matter accumulation.
    A,
    /// Eluviation zone — leached of clay, iron, and organic matter.
    E,
    /// Subsoil — zone of accumulation (illuviation) of clay, iron, carbonates.
    B,
    /// Parent material — partially weathered rock.
    C,
    /// Bedrock — unweathered rock.
    R,
}

/// A single soil horizon with properties.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let h = SoilHorizon {
///     horizon_type: HorizonType::A,
///     depth_top_cm: 0.0,
///     depth_bottom_cm: 30.0,
///     organic_matter: 0.04,
///     ph: 6.5,
///     texture: SoilTexture::Loam,
///     color: "10YR 3/2".into(),
/// };
/// assert!((h.thickness_cm() - 30.0).abs() < 0.01);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoilHorizon {
    /// Horizon type (O, A, E, B, C, R).
    pub horizon_type: HorizonType,
    /// Depth to top of horizon in cm.
    pub depth_top_cm: f64,
    /// Depth to bottom of horizon in cm.
    pub depth_bottom_cm: f64,
    /// Organic matter content as fraction (0.0-1.0).
    pub organic_matter: f64,
    /// pH value (0-14).
    pub ph: f64,
    /// Texture of this horizon.
    pub texture: SoilTexture,
    /// Color (Munsell notation or description).
    pub color: String,
}

impl SoilHorizon {
    /// Thickness of this horizon in cm.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let h = SoilHorizon {
    ///     horizon_type: HorizonType::B,
    ///     depth_top_cm: 30.0,
    ///     depth_bottom_cm: 80.0,
    ///     organic_matter: 0.01,
    ///     ph: 6.0,
    ///     texture: SoilTexture::ClayLoam,
    ///     color: "7.5YR 4/4".into(),
    /// };
    /// assert!((h.thickness_cm() - 50.0).abs() < 0.01);
    /// ```
    #[must_use]
    pub fn thickness_cm(&self) -> f64 {
        self.depth_bottom_cm - self.depth_top_cm
    }
}

/// A complete soil profile -- a vertical sequence of horizons.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let profile = SoilProfile {
///     horizons: vec![SoilHorizon {
///         horizon_type: HorizonType::A,
///         depth_top_cm: 0.0,
///         depth_bottom_cm: 25.0,
///         organic_matter: 0.03,
///         ph: 6.0,
///         texture: SoilTexture::SandyLoam,
///         color: "10YR 3/2".into(),
///     }],
///     location: "field site".into(),
/// };
/// assert!((profile.total_depth_cm() - 25.0).abs() < 0.01);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoilProfile {
    pub horizons: Vec<SoilHorizon>,
    pub location: String,
}

impl SoilProfile {
    /// Total depth of the profile in cm.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let profile = SoilProfile {
    ///     horizons: vec![SoilHorizon {
    ///         horizon_type: HorizonType::A,
    ///         depth_top_cm: 0.0,
    ///         depth_bottom_cm: 40.0,
    ///         organic_matter: 0.04,
    ///         ph: 6.5,
    ///         texture: SoilTexture::Loam,
    ///         color: "dark".into(),
    ///     }],
    ///     location: "site".into(),
    /// };
    /// assert!((profile.total_depth_cm() - 40.0).abs() < 0.01);
    /// ```
    #[must_use]
    pub fn total_depth_cm(&self) -> f64 {
        self.horizons
            .iter()
            .map(|h| h.depth_bottom_cm)
            .fold(0.0_f64, f64::max)
    }

    /// Check if the profile has a specific horizon type.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let profile = SoilProfile {
    ///     horizons: vec![SoilHorizon {
    ///         horizon_type: HorizonType::A,
    ///         depth_top_cm: 0.0,
    ///         depth_bottom_cm: 30.0,
    ///         organic_matter: 0.03,
    ///         ph: 6.0,
    ///         texture: SoilTexture::Loam,
    ///         color: "dark".into(),
    ///     }],
    ///     location: "site".into(),
    /// };
    /// assert!(profile.has_horizon(HorizonType::A));
    /// assert!(!profile.has_horizon(HorizonType::B));
    /// ```
    #[must_use]
    pub fn has_horizon(&self, ht: HorizonType) -> bool {
        self.horizons.iter().any(|h| h.horizon_type == ht)
    }

    /// Get the A horizon (topsoil) if present.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let profile = SoilProfile {
    ///     horizons: vec![SoilHorizon {
    ///         horizon_type: HorizonType::A,
    ///         depth_top_cm: 0.0,
    ///         depth_bottom_cm: 30.0,
    ///         organic_matter: 0.04,
    ///         ph: 6.5,
    ///         texture: SoilTexture::Loam,
    ///         color: "dark".into(),
    ///     }],
    ///     location: "site".into(),
    /// };
    /// assert!(profile.a_horizon().is_some());
    /// ```
    #[must_use]
    pub fn a_horizon(&self) -> Option<&SoilHorizon> {
        self.horizons
            .iter()
            .find(|h| h.horizon_type == HorizonType::A)
    }

    /// Get the B horizon (subsoil) if present.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let profile = SoilProfile {
    ///     horizons: vec![SoilHorizon {
    ///         horizon_type: HorizonType::A,
    ///         depth_top_cm: 0.0,
    ///         depth_bottom_cm: 30.0,
    ///         organic_matter: 0.03,
    ///         ph: 6.0,
    ///         texture: SoilTexture::Loam,
    ///         color: "dark".into(),
    ///     }],
    ///     location: "site".into(),
    /// };
    /// assert!(profile.b_horizon().is_none());
    /// ```
    #[must_use]
    pub fn b_horizon(&self) -> Option<&SoilHorizon> {
        self.horizons
            .iter()
            .find(|h| h.horizon_type == HorizonType::B)
    }

    /// Average organic matter content of the A horizon.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let profile = SoilProfile {
    ///     horizons: vec![SoilHorizon {
    ///         horizon_type: HorizonType::A,
    ///         depth_top_cm: 0.0,
    ///         depth_bottom_cm: 30.0,
    ///         organic_matter: 0.05,
    ///         ph: 6.5,
    ///         texture: SoilTexture::Loam,
    ///         color: "dark".into(),
    ///     }],
    ///     location: "site".into(),
    /// };
    /// let om = profile.topsoil_organic_matter().unwrap();
    /// assert!((om - 0.05).abs() < 0.001);
    /// ```
    #[must_use]
    pub fn topsoil_organic_matter(&self) -> Option<f64> {
        self.a_horizon().map(|h| h.organic_matter)
    }

    /// Simplified soil order classification from profile properties.
    ///
    /// This is a simplified key -- real taxonomy uses many more diagnostic criteria.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let profile = SoilProfile {
    ///     horizons: vec![SoilHorizon {
    ///         horizon_type: HorizonType::A,
    ///         depth_top_cm: 0.0,
    ///         depth_bottom_cm: 20.0,
    ///         organic_matter: 0.02,
    ///         ph: 6.0,
    ///         texture: SoilTexture::Sand,
    ///         color: "10YR 5/3".into(),
    ///     }],
    ///     location: "floodplain".into(),
    /// };
    /// assert_eq!(profile.classify_order(), SoilOrder::Entisol);
    /// ```
    #[must_use]
    pub fn classify_order(&self) -> SoilOrder {
        let a = self.a_horizon();
        let b = self.b_horizon();

        // Histosol: very high organic matter — an organic A horizon, or
        // ≥ 40 cm of organic O horizons (peat with no mineral A)
        let organic_o_cm: f64 = self
            .horizons
            .iter()
            .filter(|h| h.horizon_type == HorizonType::O && h.organic_matter > 0.20)
            .map(SoilHorizon::thickness_cm)
            .sum();
        if a.is_some_and(|h| h.organic_matter > 0.20) || organic_o_cm >= 40.0 {
            return SoilOrder::Histosol;
        }

        // Vertisol: very high clay content
        if a.is_some_and(|h| h.texture == SoilTexture::Clay)
            && b.is_some_and(|h| h.texture == SoilTexture::Clay)
        {
            return SoilOrder::Vertisol;
        }

        // Mollisol: thick, dark, organic-rich A horizon
        if a.is_some_and(|h| h.organic_matter > 0.03 && h.thickness_cm() > 25.0 && h.ph > 5.5) {
            return SoilOrder::Mollisol;
        }

        // Spodosol: E horizon above B with acidic pH
        if self.has_horizon(HorizonType::E) && a.is_some_and(|h| h.ph < 5.0) {
            return SoilOrder::Spodosol;
        }

        // Oxisol: very thick, clay-rich B, low pH
        if b.is_some_and(|h| h.thickness_cm() > 100.0 && h.ph < 5.5) {
            return SoilOrder::Oxisol;
        }

        // Aridisol: very low organic matter, high pH
        if a.is_some_and(|h| h.organic_matter < 0.01 && h.ph > 7.5) {
            return SoilOrder::Aridisol;
        }

        // Ultisol: clay-rich B, acidic
        if b.is_some_and(|h| {
            matches!(
                h.texture,
                SoilTexture::Clay | SoilTexture::SandyClay | SoilTexture::SiltyClay
            ) && h.ph < 5.5
        }) {
            return SoilOrder::Ultisol;
        }

        // Alfisol: clay-rich B, moderate-high pH
        if b.is_some_and(|h| {
            matches!(
                h.texture,
                SoilTexture::Clay
                    | SoilTexture::ClayLoam
                    | SoilTexture::SandyClayLoam
                    | SoilTexture::SiltyClayLoam
            ) && h.ph >= 5.5
        }) {
            return SoilOrder::Alfisol;
        }

        // Entisol: no B horizon at all
        if !self.has_horizon(HorizonType::B) {
            return SoilOrder::Entisol;
        }

        // Inceptisol: weak B horizon development (default for young soils)
        SoilOrder::Inceptisol
    }
}

/// Soil pH classification.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(classify_ph(6.8), SoilPhClass::Neutral);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SoilPhClass {
    UltraAcid,
    ExtremelyAcid,
    VeryStronglyAcid,
    StronglyAcid,
    ModeratelyAcid,
    SlightlyAcid,
    Neutral,
    SlightlyAlkaline,
    ModeratelyAlkaline,
    StronglyAlkaline,
    VeryStronglyAlkaline,
}

/// Classify soil pH into USDA categories.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert_eq!(classify_ph(4.0), SoilPhClass::ExtremelyAcid);
/// assert_eq!(classify_ph(7.0), SoilPhClass::Neutral);
/// assert_eq!(classify_ph(8.5), SoilPhClass::StronglyAlkaline);
/// ```
#[must_use]
pub fn classify_ph(ph: f64) -> SoilPhClass {
    // NRCS classes are reported to 0.1 pH unit with inclusive ranges
    // (4.5–5.0, 5.1–5.5, …), so each published upper value belongs to the
    // lower class; the thresholds sit halfway between the reported values.
    if ph < 3.45 {
        SoilPhClass::UltraAcid
    } else if ph < 4.45 {
        SoilPhClass::ExtremelyAcid
    } else if ph < 5.05 {
        SoilPhClass::VeryStronglyAcid
    } else if ph < 5.55 {
        SoilPhClass::StronglyAcid
    } else if ph < 6.05 {
        SoilPhClass::ModeratelyAcid
    } else if ph < 6.55 {
        SoilPhClass::SlightlyAcid
    } else if ph < 7.35 {
        SoilPhClass::Neutral
    } else if ph < 7.85 {
        SoilPhClass::SlightlyAlkaline
    } else if ph < 8.45 {
        SoilPhClass::ModeratelyAlkaline
    } else if ph < 9.05 {
        SoilPhClass::StronglyAlkaline
    } else {
        SoilPhClass::VeryStronglyAlkaline
    }
}

/// Cation exchange capacity estimate from clay content and organic matter.
///
/// CEC = 0.5 x clay% + 2.0 x OM%
///
/// - `clay_fraction`: clay content as fraction (0.0-1.0)
/// - `organic_matter_fraction`: OM as fraction (0.0-1.0)
///
/// Returns CEC in meq/100g (milliequivalents per 100 grams).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let cec = cation_exchange_capacity(0.30, 0.05);
/// assert!((cec - 25.0).abs() < 0.01);
/// ```
#[must_use]
pub fn cation_exchange_capacity(clay_fraction: f64, organic_matter_fraction: f64) -> f64 {
    0.5 * (clay_fraction * 100.0) + 2.0 * (organic_matter_fraction * 100.0)
}

/// Soil water holding capacity estimate.
///
/// Returns available water capacity in mm/m depth.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let awc = available_water_capacity(SoilTexture::Loam);
/// assert!((awc - 170.0).abs() < 0.01);
/// ```
#[must_use]
pub fn available_water_capacity(texture: SoilTexture) -> f64 {
    match texture {
        SoilTexture::Sand => 60.0,
        SoilTexture::LoamySand => 80.0,
        SoilTexture::SandyLoam => 120.0,
        SoilTexture::Loam => 170.0,
        SoilTexture::SiltLoam => 200.0,
        SoilTexture::Silt => 180.0,
        SoilTexture::SandyClayLoam => 140.0,
        SoilTexture::ClayLoam => 170.0,
        SoilTexture::SiltyClayLoam => 190.0,
        SoilTexture::SandyClay => 130.0,
        SoilTexture::SiltyClay => 160.0,
        SoilTexture::Clay => 150.0,
    }
}

/// Saturated hydraulic conductivity estimate from texture in mm/hr.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let k = hydraulic_conductivity_mm_hr(SoilTexture::Sand);
/// assert!((k - 210.0).abs() < 0.01);
/// ```
#[must_use]
pub fn hydraulic_conductivity_mm_hr(texture: SoilTexture) -> f64 {
    match texture {
        SoilTexture::Sand => 210.0,
        SoilTexture::LoamySand => 61.0,
        SoilTexture::SandyLoam => 26.0,
        SoilTexture::Loam => 13.0,
        SoilTexture::SiltLoam => 7.0,
        SoilTexture::Silt => 7.0,
        SoilTexture::SandyClayLoam => 4.0,
        SoilTexture::ClayLoam => 2.0,
        SoilTexture::SiltyClayLoam => 1.5,
        SoilTexture::SandyClay => 1.2,
        SoilTexture::SiltyClay => 0.9,
        SoilTexture::Clay => 0.6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_composition() {
        assert!(SoilComposition::new(0.4, 0.4, 0.2).is_some());
    }

    #[test]
    fn invalid_composition_sum() {
        assert!(SoilComposition::new(0.5, 0.5, 0.5).is_none());
    }

    #[test]
    fn negative_fraction_rejected() {
        assert!(SoilComposition::new(-0.1, 0.6, 0.5).is_none());
    }

    // --- All 12 texture classes ---

    #[test]
    fn texture_sand() {
        let s = SoilComposition::new(0.90, 0.05, 0.05).unwrap();
        assert_eq!(s.texture(), SoilTexture::Sand);
    }

    #[test]
    fn texture_loamy_sand() {
        let s = SoilComposition::new(0.82, 0.10, 0.08).unwrap();
        assert_eq!(s.texture(), SoilTexture::LoamySand);
        // 80/10/10 lies on the silt + 2·clay = 30 line, which belongs to
        // sandy loam in the NRCS definitions.
        let s = SoilComposition::new(0.80, 0.10, 0.10).unwrap();
        assert_eq!(s.texture(), SoilTexture::SandyLoam);
    }

    #[test]
    fn texture_sandy_loam() {
        let s = SoilComposition::new(0.60, 0.25, 0.15).unwrap();
        assert_eq!(s.texture(), SoilTexture::SandyLoam);
    }

    #[test]
    fn texture_loam() {
        let s = SoilComposition::new(0.40, 0.40, 0.20).unwrap();
        assert_eq!(s.texture(), SoilTexture::Loam);
    }

    #[test]
    fn texture_silt_loam() {
        let s = SoilComposition::new(0.20, 0.65, 0.15).unwrap();
        assert_eq!(s.texture(), SoilTexture::SiltLoam);
    }

    #[test]
    fn texture_silt() {
        let s = SoilComposition::new(0.05, 0.88, 0.07).unwrap();
        assert_eq!(s.texture(), SoilTexture::Silt);
    }

    #[test]
    fn texture_sandy_clay_loam() {
        let s = SoilComposition::new(0.55, 0.15, 0.30).unwrap();
        assert_eq!(s.texture(), SoilTexture::SandyClayLoam);
    }

    #[test]
    fn texture_clay_loam() {
        let s = SoilComposition::new(0.30, 0.35, 0.35).unwrap();
        assert_eq!(s.texture(), SoilTexture::ClayLoam);
    }

    #[test]
    fn texture_silty_clay_loam() {
        let s = SoilComposition::new(0.10, 0.55, 0.35).unwrap();
        assert_eq!(s.texture(), SoilTexture::SiltyClayLoam);
    }

    #[test]
    fn texture_sandy_clay() {
        let s = SoilComposition::new(0.50, 0.05, 0.45).unwrap();
        assert_eq!(s.texture(), SoilTexture::SandyClay);
    }

    #[test]
    fn texture_silty_clay() {
        let s = SoilComposition::new(0.05, 0.50, 0.45).unwrap();
        assert_eq!(s.texture(), SoilTexture::SiltyClay);
    }

    #[test]
    fn texture_clay() {
        let s = SoilComposition::new(0.20, 0.30, 0.50).unwrap();
        assert_eq!(s.texture(), SoilTexture::Clay);
    }

    // --- Soil taxonomy tests ---

    #[test]
    fn twelve_soil_orders() {
        assert_eq!(SoilOrder::ALL.len(), 12);
    }

    #[test]
    fn mollisol_high_fertility() {
        assert_eq!(SoilOrder::Mollisol.fertility(), SoilFertility::High);
    }

    #[test]
    fn oxisol_very_low_fertility() {
        assert_eq!(SoilOrder::Oxisol.fertility(), SoilFertility::VeryLow);
    }

    #[test]
    fn fertility_ordering() {
        assert!(SoilFertility::High > SoilFertility::VeryLow);
        assert!(SoilFertility::Moderate > SoilFertility::Low);
    }

    fn make_mollisol_profile() -> SoilProfile {
        SoilProfile {
            horizons: vec![
                SoilHorizon {
                    horizon_type: HorizonType::A,
                    depth_top_cm: 0.0,
                    depth_bottom_cm: 40.0,
                    organic_matter: 0.05,
                    ph: 6.5,
                    texture: SoilTexture::Loam,
                    color: "10YR 2/1".into(),
                },
                SoilHorizon {
                    horizon_type: HorizonType::B,
                    depth_top_cm: 40.0,
                    depth_bottom_cm: 100.0,
                    organic_matter: 0.01,
                    ph: 6.8,
                    texture: SoilTexture::ClayLoam,
                    color: "10YR 4/3".into(),
                },
                SoilHorizon {
                    horizon_type: HorizonType::C,
                    depth_top_cm: 100.0,
                    depth_bottom_cm: 150.0,
                    organic_matter: 0.002,
                    ph: 7.0,
                    texture: SoilTexture::SiltLoam,
                    color: "10YR 5/4".into(),
                },
            ],
            location: "Kansas prairie".into(),
        }
    }

    #[test]
    fn classify_mollisol() {
        let profile = make_mollisol_profile();
        assert_eq!(profile.classify_order(), SoilOrder::Mollisol);
    }

    #[test]
    fn classify_entisol_no_b_horizon() {
        let profile = SoilProfile {
            horizons: vec![SoilHorizon {
                horizon_type: HorizonType::A,
                depth_top_cm: 0.0,
                depth_bottom_cm: 20.0,
                organic_matter: 0.02,
                ph: 6.0,
                texture: SoilTexture::Sand,
                color: "10YR 5/3".into(),
            }],
            location: "River floodplain".into(),
        };
        assert_eq!(profile.classify_order(), SoilOrder::Entisol);
    }

    #[test]
    fn classify_histosol_high_om() {
        let profile = SoilProfile {
            horizons: vec![
                SoilHorizon {
                    horizon_type: HorizonType::O,
                    depth_top_cm: 0.0,
                    depth_bottom_cm: 10.0,
                    organic_matter: 0.50,
                    ph: 4.5,
                    texture: SoilTexture::Loam,
                    color: "5YR 2/1".into(),
                },
                SoilHorizon {
                    horizon_type: HorizonType::A,
                    depth_top_cm: 10.0,
                    depth_bottom_cm: 50.0,
                    organic_matter: 0.30,
                    ph: 4.5,
                    texture: SoilTexture::SiltLoam,
                    color: "10YR 2/1".into(),
                },
            ],
            location: "Bog".into(),
        };
        assert_eq!(profile.classify_order(), SoilOrder::Histosol);
    }

    #[test]
    fn profile_total_depth() {
        let profile = make_mollisol_profile();
        assert!((profile.total_depth_cm() - 150.0).abs() < 0.01);
    }

    #[test]
    fn horizon_thickness() {
        let h = SoilHorizon {
            horizon_type: HorizonType::A,
            depth_top_cm: 0.0,
            depth_bottom_cm: 30.0,
            organic_matter: 0.04,
            ph: 6.0,
            texture: SoilTexture::Loam,
            color: "dark".into(),
        };
        assert!((h.thickness_cm() - 30.0).abs() < 0.01);
    }

    #[test]
    fn ph_classification() {
        assert_eq!(classify_ph(4.0), SoilPhClass::ExtremelyAcid);
        assert_eq!(classify_ph(5.2), SoilPhClass::StronglyAcid);
        assert_eq!(classify_ph(6.8), SoilPhClass::Neutral);
        assert_eq!(classify_ph(7.5), SoilPhClass::SlightlyAlkaline);
        assert_eq!(classify_ph(8.5), SoilPhClass::StronglyAlkaline);
    }

    #[test]
    fn ph_classification_nrcs_inclusive_ranges() {
        use SoilPhClass::*;
        // Each NRCS range's published upper value belongs to that class.
        for (ph, class) in [
            (3.4, UltraAcid),
            (3.5, ExtremelyAcid),
            (4.4, ExtremelyAcid),
            (4.5, VeryStronglyAcid),
            (5.0, VeryStronglyAcid),
            (5.1, StronglyAcid),
            (5.5, StronglyAcid),
            (5.6, ModeratelyAcid),
            (6.0, ModeratelyAcid),
            (6.1, SlightlyAcid),
            (6.5, SlightlyAcid),
            (6.6, Neutral),
            (7.3, Neutral),
            (7.4, SlightlyAlkaline),
            (7.8, SlightlyAlkaline),
            (7.9, ModeratelyAlkaline),
            (8.4, ModeratelyAlkaline),
            (8.5, StronglyAlkaline),
            (9.0, StronglyAlkaline),
            (9.1, VeryStronglyAlkaline),
        ] {
            assert_eq!(classify_ph(ph), class, "pH {ph}");
        }
    }

    /// Reference USDA classes, sand/silt/clay in percent, away from
    /// boundaries (the points the 1.1.0 classifier got wrong included).
    #[test]
    fn usda_texture_reference_points() {
        use SoilTexture::*;
        for (sand, silt, clay, class) in [
            (92.0, 4.0, 4.0, Sand),
            (86.0, 5.0, 9.0, LoamySand),
            (90.0, 0.0, 10.0, LoamySand),
            (80.0, 12.0, 8.0, LoamySand),
            (72.0, 15.0, 13.0, SandyLoam),
            (65.0, 25.0, 10.0, SandyLoam),
            (45.0, 40.0, 15.0, Loam),
            (40.0, 40.0, 20.0, Loam),
            (50.0, 30.0, 20.0, Loam),
            (20.0, 65.0, 15.0, SiltLoam),
            (5.0, 88.0, 7.0, Silt),
            (60.0, 15.0, 25.0, SandyClayLoam),
            (35.0, 32.0, 33.0, ClayLoam),
            (25.0, 45.0, 30.0, ClayLoam),
            (10.0, 58.0, 32.0, SiltyClayLoam),
            (55.0, 8.0, 37.0, SandyClay),
            (5.0, 48.0, 47.0, SiltyClay),
            (20.0, 20.0, 60.0, Clay),
        ] {
            let c = SoilComposition::new(sand / 100.0, silt / 100.0, clay / 100.0).unwrap();
            assert_eq!(c.texture(), class, "{sand}/{silt}/{clay}");
        }
    }

    #[test]
    fn usda_texture_all_classes_reachable_on_grid() {
        let mut seen = std::collections::HashSet::new();
        for clay in 0..=100 {
            for silt in 0..=(100 - clay) {
                let sand = 100 - clay - silt;
                let c = SoilComposition::new(
                    f64::from(sand) / 100.0,
                    f64::from(silt) / 100.0,
                    f64::from(clay) / 100.0,
                )
                .unwrap();
                seen.insert(format!("{:?}", c.texture()));
            }
        }
        assert_eq!(seen.len(), 12);
    }

    #[test]
    fn composition_rejects_non_finite_and_bad_serde() {
        assert!(SoilComposition::new(f64::NAN, 0.4, 0.2).is_none());
        assert!(SoilComposition::new(f64::INFINITY, 0.4, 0.2).is_none());
        assert!(SoilComposition::new(1.2, -0.1, -0.1).is_none());
        let bad = r#"{"sand":0.9,"silt":0.9,"clay":0.9}"#;
        assert!(serde_json::from_str::<SoilComposition>(bad).is_err());
        let good = SoilComposition::new(0.4, 0.4, 0.2).unwrap();
        let json = serde_json::to_string(&good).unwrap();
        let back: SoilComposition = serde_json::from_str(&json).unwrap();
        assert!((back.sand - 0.4).abs() < 1e-12 && (back.clay - 0.2).abs() < 1e-12);
    }

    #[test]
    fn histosol_from_thick_o_horizons() {
        // A peat with only organic O horizons (1.1.0: Entisol)
        let horizon = |top: f64, bottom: f64| SoilHorizon {
            horizon_type: HorizonType::O,
            depth_top_cm: top,
            depth_bottom_cm: bottom,
            organic_matter: 0.8,
            ph: 4.2,
            texture: SoilTexture::Loam,
            color: "10YR 2/1".into(),
        };
        let peat = SoilProfile {
            horizons: vec![horizon(0.0, 30.0), horizon(30.0, 90.0)],
            location: "fen".into(),
        };
        assert_eq!(peat.classify_order(), SoilOrder::Histosol);
        // A thin litter layer over mineral soil is not a Histosol
        let mut forest = make_mollisol_profile();
        forest.horizons.insert(0, horizon(0.0, 5.0));
        assert_ne!(forest.classify_order(), SoilOrder::Histosol);
    }

    #[test]
    fn soil_enum_serde_roundtrip() {
        for t in [
            SoilTexture::Sand,
            SoilTexture::SiltyClayLoam,
            SoilTexture::Clay,
        ] {
            let back: SoilTexture =
                serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
            assert_eq!(t, back);
        }
        for o in [SoilOrder::Histosol, SoilOrder::Oxisol, SoilOrder::Gelisol] {
            let back: SoilOrder =
                serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
            assert_eq!(o, back);
        }
        for f in [SoilFertility::VeryLow, SoilFertility::High] {
            let back: SoilFertility =
                serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
            assert_eq!(f, back);
        }
        for h in [HorizonType::O, HorizonType::B, HorizonType::R] {
            let back: HorizonType =
                serde_json::from_str(&serde_json::to_string(&h).unwrap()).unwrap();
            assert_eq!(h, back);
        }
        let p = SoilPhClass::SlightlyAcid;
        let back: SoilPhClass = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(p, back);
        let profile = make_mollisol_profile();
        let json = serde_json::to_string(&profile).unwrap();
        let back: SoilProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(back.horizons.len(), profile.horizons.len());
        assert_eq!(back.classify_order(), profile.classify_order());
    }

    #[test]
    fn cec_increases_with_clay_and_om() {
        let low = cation_exchange_capacity(0.10, 0.01);
        let high = cation_exchange_capacity(0.50, 0.05);
        assert!(high > low);
    }

    #[test]
    fn awc_sand_lowest() {
        let sand_awc = available_water_capacity(SoilTexture::Sand);
        let loam_awc = available_water_capacity(SoilTexture::Loam);
        assert!(sand_awc < loam_awc);
    }

    #[test]
    fn ksat_sand_highest() {
        let sand_k = hydraulic_conductivity_mm_hr(SoilTexture::Sand);
        let clay_k = hydraulic_conductivity_mm_hr(SoilTexture::Clay);
        assert!(sand_k > clay_k);
    }

    #[test]
    fn topsoil_organic_matter_from_profile() {
        let profile = make_mollisol_profile();
        let om = profile.topsoil_organic_matter().unwrap();
        assert!((om - 0.05).abs() < 0.001);
    }
}
