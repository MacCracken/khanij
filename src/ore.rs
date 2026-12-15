use serde::{Deserialize, Serialize};

/// Ore deposit type.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let dt = DepositType::Porphyry;
/// assert_eq!(dt, DepositType::Porphyry);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum DepositType {
    Vein,
    Placer,
    Massive,
    Disseminated,
    Skarn,
    Porphyry,
}

/// Resource confidence classification (JORC/CIM/NI 43-101 style).
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert!(ResourceCategory::Inferred < ResourceCategory::Measured);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ResourceCategory {
    /// Lowest confidence — inferred from limited data.
    Inferred,
    /// Moderate confidence — reasonably estimated from adequate data.
    Indicated,
    /// Highest confidence — estimated with high level of confidence.
    Measured,
}

/// An ore deposit with validated fields.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let d = OreDeposit::new("Gold", DepositType::Vein, 0.01, 200.0, 50_000.0);
/// assert!(d.is_some());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "OreDepositRaw")]
pub struct OreDeposit {
    pub mineral: String,
    pub deposit_type: DepositType,
    pub grade: f64,   // fraction (0.0-1.0) of target mineral
    pub depth_m: f64, // positive depth in metres
    pub tonnage: f64, // metric tonnes (positive)
}

/// Unvalidated wire form of [`OreDeposit`]; deserialization goes through
/// [`OreDeposit::new`].
#[derive(Deserialize)]
#[serde(rename = "OreDeposit")]
struct OreDepositRaw {
    mineral: String,
    deposit_type: DepositType,
    grade: f64,
    depth_m: f64,
    tonnage: f64,
}

impl TryFrom<OreDepositRaw> for OreDeposit {
    type Error = crate::KhanijError;

    fn try_from(raw: OreDepositRaw) -> Result<Self, Self::Error> {
        let (grade, depth, tonnage) = (raw.grade, raw.depth_m, raw.tonnage);
        Self::new(raw.mineral, raw.deposit_type, grade, depth, tonnage).ok_or_else(|| {
            crate::KhanijError::InvalidComposition(format!(
                "ore deposit grade {grade} must be in 0-1, depth {depth} m and tonnage {tonnage} finite and > 0"
            ))
        })
    }
}

impl OreDeposit {
    /// Create a new ore deposit with validated fields.
    /// Returns `None` if grade is not in `[0.0, 1.0]`, depth is not positive,
    /// or tonnage is not positive.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let valid = OreDeposit::new("Cu", DepositType::Porphyry, 0.02, 500.0, 1e5);
    /// assert!(valid.is_some());
    /// let invalid = OreDeposit::new("Cu", DepositType::Porphyry, -0.1, 500.0, 1e5);
    /// assert!(invalid.is_none());
    /// ```
    #[must_use]
    pub fn new(
        mineral: impl Into<String>,
        deposit_type: DepositType,
        grade: f64,
        depth_m: f64,
        tonnage: f64,
    ) -> Option<Self> {
        let positive = |x: f64| x > 0.0 && x.is_finite();
        if !(0.0..=1.0).contains(&grade) || !positive(depth_m) || !positive(tonnage) {
            return None;
        }
        Some(Self {
            mineral: mineral.into(),
            deposit_type,
            grade,
            depth_m,
            tonnage,
        })
    }

    /// Contained metal in tonnes (grade × tonnage).
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let d = OreDeposit::new("Cu", DepositType::Porphyry, 0.05, 100.0, 1_000_000.0).unwrap();
    /// assert!((d.contained_metal() - 50_000.0).abs() < 1.0);
    /// ```
    #[must_use]
    pub fn contained_metal(&self) -> f64 {
        self.grade * self.tonnage
    }

    /// Revenue estimate at a given metal price (contained metal × price).
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let d = OreDeposit::new("Au", DepositType::Vein, 0.001, 200.0, 1e6).unwrap();
    /// let rev = d.gross_revenue(60_000_000.0);
    /// assert!(rev > 0.0);
    /// ```
    #[must_use]
    pub fn gross_revenue(&self, price_per_tonne: f64) -> f64 {
        self.contained_metal() * price_per_tonne
    }

    /// Stripping ratio estimate: depth-based proxy for open-pit vs underground.
    /// Returns an approximate waste-to-ore ratio of depth / 50 m, at least
    /// 1:1 — 1:1 down to 50 m, 2:1 at 100 m, 10:1 at 500 m.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let d = OreDeposit::new("Cu", DepositType::Porphyry, 0.02, 500.0, 1e5).unwrap();
    /// assert!(d.stripping_ratio() > 1.0);
    /// ```
    #[must_use]
    pub fn stripping_ratio(&self) -> f64 {
        // Linear in depth: 1:1 to 50 m, 10:1 at 500 m
        (self.depth_m / 50.0).max(1.0)
    }
}

/// A tonnage-grade data point for building curves.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let pt = TonnageGradePoint {
///     cutoff_grade: 0.01,
///     tonnage_above_cutoff: 5000.0,
///     average_grade_above_cutoff: 0.025,
/// };
/// assert!(pt.tonnage_above_cutoff > 0.0);
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TonnageGradePoint {
    pub cutoff_grade: f64,
    pub tonnage_above_cutoff: f64,
    pub average_grade_above_cutoff: f64,
}

/// Upper limit on `cutoff_steps` in [`tonnage_grade_curve`].
pub const MAX_CUTOFF_STEPS: usize = 100_000;

/// Build a tonnage-grade curve from a set of block grades.
///
/// Given a list of `(tonnage, grade)` blocks, computes at each cutoff grade
/// the total tonnage and average grade above that cutoff.
///
/// - `blocks`: slice of `(tonnage, grade)` pairs
/// - `cutoff_steps`: number of equal intervals between the minimum and
///   maximum block grade (capped at [`MAX_CUTOFF_STEPS`])
///
/// Returns `cutoff_steps + 1` [`TonnageGradePoint`]s from the lowest cutoff
/// (the minimum grade) to the highest (exactly the maximum grade), or a
/// single point when every block has the same grade. Empty input or zero
/// steps gives an empty vector.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let blocks = vec![(1000.0, 0.01), (2000.0, 0.02), (500.0, 0.05)];
/// let curve = tonnage_grade_curve(&blocks, 4);
/// assert_eq!(curve.len(), 5);
/// assert!(curve[0].tonnage_above_cutoff >= curve.last().unwrap().tonnage_above_cutoff);
/// // The top cutoff still contains the richest block
/// assert_eq!(curve.last().unwrap().tonnage_above_cutoff, 500.0);
/// ```
#[must_use]
pub fn tonnage_grade_curve(blocks: &[(f64, f64)], cutoff_steps: usize) -> Vec<TonnageGradePoint> {
    if blocks.is_empty() || cutoff_steps == 0 {
        return Vec::new();
    }
    let cutoff_steps = cutoff_steps.min(MAX_CUTOFF_STEPS);

    let min_grade = blocks.iter().map(|b| b.1).fold(f64::INFINITY, f64::min);
    let max_grade = blocks.iter().map(|b| b.1).fold(f64::NEG_INFINITY, f64::max);

    if (max_grade - min_grade).abs() < f64::EPSILON {
        let total_tonnage: f64 = blocks.iter().map(|b| b.0).sum();
        return vec![TonnageGradePoint {
            cutoff_grade: min_grade,
            tonnage_above_cutoff: total_tonnage,
            average_grade_above_cutoff: min_grade,
        }];
    }

    let step = (max_grade - min_grade) / cutoff_steps as f64;
    (0..=cutoff_steps)
        .map(|i| {
            // min + step·n can round above max; pin the last cutoff so the
            // richest block is always counted.
            let cutoff = if i == cutoff_steps {
                max_grade
            } else {
                min_grade + step * i as f64
            };
            let mut total_tonnage = 0.0;
            let mut weighted_grade = 0.0;
            for &(t, g) in blocks {
                if g >= cutoff {
                    total_tonnage += t;
                    weighted_grade += t * g;
                }
            }
            let avg = if total_tonnage > 0.0 {
                weighted_grade / total_tonnage
            } else {
                0.0
            };
            TonnageGradePoint {
                cutoff_grade: cutoff,
                tonnage_above_cutoff: total_tonnage,
                average_grade_above_cutoff: avg,
            }
        })
        .collect()
}

/// Cutoff grade: the minimum grade at which mining is profitable.
///
/// Solves for the grade where `grade × price × recovery = cost_per_tonne`.
///
/// - `price_per_tonne`: metal price per tonne of pure metal
/// - `cost_per_tonne`: total mining + processing cost per tonne of ore
/// - `recovery`: metallurgical recovery fraction (0.0-1.0, typically 0.7-0.95)
///
/// Returns the cutoff grade as a fraction, or `None` when mining is
/// uneconomic at any grade (cutoff > 1), the price, cost or recovery is not
/// finite, the price is not positive, the cost is negative, or recovery is
/// outside (0, 1].
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let cog = cutoff_grade(60_000_000.0, 50.0, 0.90).unwrap();
/// assert!(cog > 0.0 && cog < 0.001);
/// ```
#[must_use]
pub fn cutoff_grade(price_per_tonne: f64, cost_per_tonne: f64, recovery: f64) -> Option<f64> {
    if !(price_per_tonne > 0.0 && price_per_tonne.is_finite())
        || !(cost_per_tonne >= 0.0 && cost_per_tonne.is_finite())
        || !(recovery > 0.0 && recovery <= 1.0)
    {
        return None;
    }
    let cog = cost_per_tonne / (price_per_tonne * recovery);
    if cog > 1.0 {
        None // uneconomic at any grade
    } else {
        Some(cog)
    }
}

/// Relative decline in per-tonne revenue from the first to the last tonne
/// mined in [`is_economically_viable`] (later tonnes are slightly harder to
/// extract): revenue per tonne falls as e^(−k·t/T).
const VIABILITY_DECLINE: f64 = 1e-4;

/// Economic viability check: does the deposit's revenue exceed the
/// extraction cost?
///
/// Revenue is grade × price integrated over the tonnage with a small
/// diminishing return, ∫₀ᵀ g·p·e^(−k·t/T) dt = g·p·T·(1 − e^(−k))/k with
/// k = 10⁻⁴ (a 0.005 % average discount). Returns `false` for non-finite or
/// non-positive tonnage and for any NaN input.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// assert!(is_economically_viable(0.05, 1_000_000.0, 5000.0, 100_000_000.0));
/// assert!(!is_economically_viable(0.05, 0.0, 5000.0, 1.0));
/// ```
#[must_use]
pub fn is_economically_viable(
    grade: f64,
    tonnage: f64,
    price_per_tonne: f64,
    extraction_cost: f64,
) -> bool {
    if !(tonnage > 0.0 && tonnage.is_finite()) {
        return false;
    }
    let k = VIABILITY_DECLINE;
    let revenue = grade * price_per_tonne * tonnage * (-(-k).exp_m1() / k);
    revenue > extraction_cost
}

/// Net present value of a deposit mined over `years` at a given discount rate.
///
/// - `annual_revenue`: expected yearly revenue
/// - `annual_cost`: expected yearly operating cost
/// - `discount_rate`: continuously compounded annual rate r (e.g., 0.08);
///   for an effective annual rate i use r = ln(1 + i)
/// - `years`: mine life in years (may be infinite)
///
/// Cash flows arrive continuously, so NPV = ∫₀ᵀ (R − C)·e^(−r·t) dt
/// = (R − C)·(1 − e^(−rT))/r, and (R − C)·T when r = 0. Returns `None` for a
/// negative or non-finite rate, non-positive or NaN years, non-finite cash
/// flows, or an infinite life at r = 0.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let npv = net_present_value(10_000_000.0, 7_000_000.0, 0.08, 10.0).unwrap();
/// assert!((npv - 3.0e6 * (1.0 - (-0.8_f64).exp()) / 0.08).abs() < 1.0);
/// // A perpetuity is net / r
/// let perp = net_present_value(10.0, 7.0, 0.08, f64::INFINITY).unwrap();
/// assert!((perp - 37.5).abs() < 1e-9);
/// ```
#[must_use]
pub fn net_present_value(
    annual_revenue: f64,
    annual_cost: f64,
    discount_rate: f64,
    years: f64,
) -> Option<f64> {
    if !(discount_rate >= 0.0 && discount_rate.is_finite()) || years.is_nan() || years <= 0.0 {
        return None;
    }
    let net_annual = annual_revenue - annual_cost;
    if !net_annual.is_finite() {
        return None;
    }
    if discount_rate == 0.0 {
        return years.is_finite().then_some(net_annual * years);
    }
    // −expm1(−rT) = 1 − e^(−rT), accurate for small rT; → 1 as T → ∞
    Some(net_annual * -(-discount_rate * years).exp_m1() / discount_rate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_grade_viable() {
        assert!(is_economically_viable(
            0.05,
            1_000_000.0,
            5000.0,
            100_000_000.0
        ));
    }

    #[test]
    fn low_grade_not_viable() {
        assert!(!is_economically_viable(0.001, 1000.0, 100.0, 1_000_000.0));
    }

    #[test]
    fn deposit_serde() {
        let d = OreDeposit::new("Gold", DepositType::Vein, 0.01, 200.0, 50_000.0).unwrap();
        let json = serde_json::to_string(&d).unwrap();
        let back: OreDeposit = serde_json::from_str(&json).unwrap();
        assert_eq!(back.mineral, "Gold");
    }

    #[test]
    fn validated_deposit_rejects_invalid_grade() {
        assert!(OreDeposit::new("Iron", DepositType::Massive, -0.1, 100.0, 1000.0).is_none());
        assert!(OreDeposit::new("Iron", DepositType::Massive, 1.5, 100.0, 1000.0).is_none());
    }

    #[test]
    fn validated_deposit_rejects_invalid_depth() {
        assert!(OreDeposit::new("Iron", DepositType::Massive, 0.5, -10.0, 1000.0).is_none());
        assert!(OreDeposit::new("Iron", DepositType::Massive, 0.5, 0.0, 1000.0).is_none());
    }

    #[test]
    fn validated_deposit_rejects_invalid_tonnage() {
        assert!(OreDeposit::new("Iron", DepositType::Massive, 0.5, 100.0, -500.0).is_none());
        assert!(OreDeposit::new("Iron", DepositType::Massive, 0.5, 100.0, 0.0).is_none());
    }

    #[test]
    fn valid_deposit_created() {
        let d = OreDeposit::new("Copper", DepositType::Porphyry, 0.02, 500.0, 100_000.0);
        assert!(d.is_some());
    }

    #[test]
    fn contained_metal() {
        let d = OreDeposit::new("Cu", DepositType::Porphyry, 0.05, 100.0, 1_000_000.0).unwrap();
        assert!((d.contained_metal() - 50_000.0).abs() < 1.0);
    }

    #[test]
    fn cutoff_grade_gold() {
        // Gold at $60M/t, mining cost $50/t ore, 90% recovery
        let cog = cutoff_grade(60_000_000.0, 50.0, 0.90).unwrap();
        // cog = 50 / (60_000_000 * 0.9) ≈ 9.26e-7
        assert!(cog > 0.0 && cog < 0.001);
    }

    #[test]
    fn cutoff_grade_uneconomic() {
        // Price too low to cover costs at any grade
        assert!(cutoff_grade(10.0, 100.0, 0.90).is_none());
    }

    #[test]
    fn tonnage_grade_curve_basic() {
        let blocks = vec![
            (1000.0, 0.01),
            (2000.0, 0.02),
            (1500.0, 0.03),
            (500.0, 0.05),
        ];
        let curve = tonnage_grade_curve(&blocks, 4);
        assert_eq!(curve.len(), 5); // 0..=4 cutoff steps
        // At lowest cutoff, all tonnage included
        assert!((curve[0].tonnage_above_cutoff - 5000.0).abs() < 1.0);
        // Tonnage decreases as cutoff increases
        for pair in curve.windows(2) {
            assert!(pair[1].tonnage_above_cutoff <= pair[0].tonnage_above_cutoff);
        }
        // Average grade above cutoff increases as cutoff increases
        for pair in curve.windows(2) {
            if pair[1].tonnage_above_cutoff > 0.0 {
                assert!(pair[1].average_grade_above_cutoff >= pair[0].average_grade_above_cutoff);
            }
        }
    }

    #[test]
    fn tonnage_grade_empty() {
        assert!(tonnage_grade_curve(&[], 10).is_empty());
    }

    #[test]
    fn npv_positive_project() {
        let npv = net_present_value(10_000_000.0, 7_000_000.0, 0.08, 10.0).unwrap();
        assert!(npv > 0.0); // net $3M/yr for 10 years at 8% discount
    }

    #[test]
    fn npv_negative_project() {
        let npv = net_present_value(5_000_000.0, 8_000_000.0, 0.10, 5.0).unwrap();
        assert!(npv < 0.0); // losing $3M/yr
    }

    #[test]
    fn resource_category_ordering() {
        assert!(ResourceCategory::Inferred < ResourceCategory::Indicated);
        assert!(ResourceCategory::Indicated < ResourceCategory::Measured);
    }

    #[test]
    fn stripping_ratio_increases_with_depth() {
        let shallow = OreDeposit::new("Cu", DepositType::Porphyry, 0.02, 50.0, 100_000.0).unwrap();
        let deep = OreDeposit::new("Cu", DepositType::Porphyry, 0.02, 500.0, 100_000.0).unwrap();
        assert!(deep.stripping_ratio() > shallow.stripping_ratio());
    }

    #[test]
    fn gross_revenue() {
        let d = OreDeposit::new("Au", DepositType::Vein, 0.001, 200.0, 1_000_000.0).unwrap();
        let rev = d.gross_revenue(60_000_000.0); // gold ~$60M/t
        // 1000t contained * $60M = $60B
        assert!((rev - 60_000_000_000.0).abs() < 1_000_000.0);
    }

    #[test]
    fn tonnage_grade_top_cutoff_keeps_richest_block() {
        // 1.1.0: min + step·7 rounded to 0.9100000000000001 > 0.91 → empty
        let blocks = [(1000.0, 0.01), (500.0, 0.91)];
        let curve = tonnage_grade_curve(&blocks, 7);
        let last = curve.last().unwrap();
        assert_eq!(last.cutoff_grade, 0.91);
        assert_eq!(last.tonnage_above_cutoff, 500.0);
        assert!((last.average_grade_above_cutoff - 0.91).abs() < 1e-12);
    }

    #[test]
    fn tonnage_grade_huge_steps_capped() {
        // 1.1.0 panicked with "capacity overflow" for usize::MAX
        let curve = tonnage_grade_curve(&[(1.0, 0.1), (1.0, 0.2)], usize::MAX);
        assert_eq!(curve.len(), MAX_CUTOFF_STEPS + 1);
    }

    #[test]
    fn cutoff_grade_rejects_bad_inputs() {
        assert!(cutoff_grade(1000.0, -50.0, 0.9).is_none());
        assert!(cutoff_grade(f64::NAN, 50.0, 0.9).is_none());
        assert!(cutoff_grade(1000.0, f64::NAN, 0.9).is_none());
        assert!(cutoff_grade(1000.0, 50.0, f64::NAN).is_none());
        assert!(cutoff_grade(f64::INFINITY, 50.0, 0.9).is_none());
        assert_eq!(cutoff_grade(1000.0, 0.0, 0.9), Some(0.0));
    }

    #[test]
    fn npv_closed_form() {
        let npv = net_present_value(10e6, 7e6, 0.08, 10.0).unwrap();
        assert!((npv - 3e6 * (1.0 - (-0.8_f64).exp()) / 0.08).abs() < 1e-6);
        assert_eq!(net_present_value(10.0, 7.0, 0.0, 4.0), Some(12.0));
        assert!(net_present_value(10.0, 7.0, 0.0, f64::INFINITY).is_none());
        assert!(net_present_value(10.0, 7.0, f64::NAN, 4.0).is_none());
        assert!(net_present_value(10.0, 7.0, 0.05, f64::NAN).is_none());
        assert!(net_present_value(f64::NAN, 7.0, 0.05, 4.0).is_none());
    }

    #[test]
    fn viability_closed_form_and_degenerate() {
        assert!(!is_economically_viable(0.05, 0.0, 5000.0, 1.0));
        assert!(!is_economically_viable(f64::NAN, 1e6, 5000.0, 1.0));
        // Revenue is 0.99995 of grade·price·tonnage
        let full = 0.05 * 5000.0 * 1e6;
        assert!(is_economically_viable(0.05, 1e6, 5000.0, full * 0.9999));
        assert!(!is_economically_viable(0.05, 1e6, 5000.0, full * 0.99996));
    }

    #[test]
    fn deposit_rejects_non_finite_and_bad_serde() {
        assert!(OreDeposit::new("Au", DepositType::Vein, 0.01, f64::NAN, 1e4).is_none());
        assert!(OreDeposit::new("Au", DepositType::Vein, 0.01, 100.0, f64::INFINITY).is_none());
        let bad = r#"{"mineral":"x","deposit_type":"Vein","grade":5.0,"depth_m":-1,"tonnage":-1}"#;
        assert!(serde_json::from_str::<OreDeposit>(bad).is_err());
        let d = OreDeposit::new("Cu", DepositType::Porphyry, 0.006, 300.0, 1e8).unwrap();
        let back: OreDeposit = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
        assert_eq!(back.deposit_type, d.deposit_type);
        assert_eq!(back.tonnage, d.tonnage);
    }

    #[test]
    fn ore_enum_serde_roundtrip() {
        for t in [DepositType::Vein, DepositType::Skarn, DepositType::Porphyry] {
            let back: DepositType =
                serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
            assert_eq!(t, back);
        }
        for c in [ResourceCategory::Inferred, ResourceCategory::Measured] {
            let back: ResourceCategory =
                serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
            assert_eq!(c, back);
        }
        let pt = TonnageGradePoint {
            cutoff_grade: 0.01,
            tonnage_above_cutoff: 5.0,
            average_grade_above_cutoff: 0.02,
        };
        let back: TonnageGradePoint =
            serde_json::from_str(&serde_json::to_string(&pt).unwrap()).unwrap();
        assert_eq!(back.tonnage_above_cutoff, pt.tonnage_above_cutoff);
    }
}
