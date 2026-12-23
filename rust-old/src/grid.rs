use serde::{Deserialize, Serialize};

/// A geologic unit representing a distinct rock body.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let unit = GeologicUnit {
///     name: "Basalt".into(),
///     rock_type: "igneous".into(),
///     age_ma: 65.0,
/// };
/// assert_eq!(unit.name, "Basalt");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeologicUnit {
    pub name: String,
    pub rock_type: String,
    pub age_ma: f64,
}

/// Strike and dip measurement for a geologic surface.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let sd = StrikeDip { strike_deg: 45.0, dip_deg: 30.0 };
/// assert!((sd.dip_direction() - 135.0).abs() < 1e-6);
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct StrikeDip {
    pub strike_deg: f64,
    pub dip_deg: f64,
}

impl StrikeDip {
    /// Returns the dip direction in degrees (strike + 90, right-hand rule),
    /// wrapped to [0, 360) for any finite strike, including negative ones.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let sd = StrikeDip { strike_deg: 300.0, dip_deg: 60.0 };
    /// assert!((sd.dip_direction() - 30.0).abs() < 1e-6);
    /// ```
    #[must_use]
    pub fn dip_direction(&self) -> f64 {
        let d = (self.strike_deg + 90.0).rem_euclid(360.0);
        // rem_euclid can round a tiny negative input up to exactly 360.0
        if d >= 360.0 { 0.0 } else { d }
    }
}

/// A 2D spatial grid of optional geologic units.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mut grid = GeologicGrid::new(3, 3, 10.0);
/// assert!(grid.get(0, 0).is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "GeologicGridRaw")]
pub struct GeologicGrid {
    pub nx: usize,
    pub ny: usize,
    pub cell_size_m: f64,
    cells: Vec<Option<GeologicUnit>>,
}

/// Unvalidated wire form of [`GeologicGrid`]: deserialization checks that
/// `cells` holds exactly `nx × ny` entries.
#[derive(Deserialize)]
#[serde(rename = "GeologicGrid")]
struct GeologicGridRaw {
    nx: usize,
    ny: usize,
    cell_size_m: f64,
    cells: Vec<Option<GeologicUnit>>,
}

impl TryFrom<GeologicGridRaw> for GeologicGrid {
    type Error = crate::KhanijError;

    fn try_from(raw: GeologicGridRaw) -> Result<Self, Self::Error> {
        match raw.nx.checked_mul(raw.ny) {
            Some(n) if n == raw.cells.len() => Ok(Self {
                nx: raw.nx,
                ny: raw.ny,
                cell_size_m: raw.cell_size_m,
                cells: raw.cells,
            }),
            _ => Err(crate::KhanijError::ComputationError(format!(
                "geologic grid {}×{} needs {} cells, got {}",
                raw.nx,
                raw.ny,
                raw.nx.saturating_mul(raw.ny),
                raw.cells.len()
            ))),
        }
    }
}

impl GeologicGrid {
    /// Creates a new grid with the given dimensions and cell size.
    /// All cells are initially `None`.
    ///
    /// If `nx × ny` overflows `usize` or cannot be allocated the grid is
    /// created empty (0 × 0); use [`GeologicGrid::try_new`] to detect that.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let grid = GeologicGrid::new(4, 3, 10.0);
    /// assert_eq!(grid.nx, 4);
    /// assert_eq!(grid.ny, 3);
    /// ```
    #[must_use]
    pub fn new(nx: usize, ny: usize, cell_size_m: f64) -> Self {
        Self::try_new(nx, ny, cell_size_m).unwrap_or_else(|| {
            tracing::warn!(
                nx,
                ny,
                "GeologicGrid too large to allocate; creating an empty grid"
            );
            Self {
                nx: 0,
                ny: 0,
                cell_size_m,
                cells: Vec::new(),
            }
        })
    }

    /// Creates a new grid, or `None` if `nx × ny` overflows `usize` or the
    /// cell storage cannot be allocated.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// assert!(GeologicGrid::try_new(4, 3, 10.0).is_some());
    /// assert!(GeologicGrid::try_new(usize::MAX, 2, 10.0).is_none());
    /// ```
    #[must_use]
    pub fn try_new(nx: usize, ny: usize, cell_size_m: f64) -> Option<Self> {
        let n = nx.checked_mul(ny)?;
        let mut cells = Vec::new();
        cells.try_reserve_exact(n).ok()?; // `vec![None; n]` panics on capacity overflow
        cells.resize(n, None);
        Some(Self {
            nx,
            ny,
            cell_size_m,
            cells,
        })
    }

    /// Number of stored cells (`nx × ny` unless the public dimensions were
    /// changed after construction).
    #[inline]
    pub(crate) fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// Flat index of (x, y), or `None` when outside the grid (also guards
    /// against `nx`/`ny` having been changed after construction).
    #[inline]
    fn index(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.nx || y >= self.ny {
            return None;
        }
        let i = y.checked_mul(self.nx)?.checked_add(x)?;
        (i < self.cells.len()).then_some(i)
    }

    /// Sets the geologic unit at grid position (x, y).
    ///
    /// A position outside the grid is ignored (and logged at `warn` level);
    /// use [`GeologicGrid::try_set`] to detect it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let mut grid = GeologicGrid::new(3, 3, 1.0);
    /// let unit = GeologicUnit { name: "Granite".into(), rock_type: "igneous".into(), age_ma: 300.0 };
    /// grid.set(1, 1, unit.clone());
    /// assert_eq!(grid.get(1, 1).unwrap(), &unit);
    /// ```
    pub fn set(&mut self, x: usize, y: usize, unit: GeologicUnit) {
        if self.try_set(x, y, unit).is_err() {
            tracing::warn!(
                x,
                y,
                nx = self.nx,
                ny = self.ny,
                "GeologicGrid::set out of bounds"
            );
        }
    }

    /// Sets the geologic unit at grid position (x, y), or returns an error
    /// if the position is outside the grid.
    ///
    /// # Errors
    ///
    /// [`KhanijError::ComputationError`](crate::KhanijError::ComputationError)
    /// when `x >= nx` or `y >= ny`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let mut grid = GeologicGrid::new(3, 3, 1.0);
    /// let unit = GeologicUnit { name: "Granite".into(), rock_type: "igneous".into(), age_ma: 300.0 };
    /// assert!(grid.try_set(2, 2, unit.clone()).is_ok());
    /// assert!(grid.try_set(3, 0, unit).is_err());
    /// ```
    pub fn try_set(&mut self, x: usize, y: usize, unit: GeologicUnit) -> crate::Result<()> {
        let i = self.index(x, y).ok_or_else(|| {
            crate::KhanijError::ComputationError(format!(
                "grid position ({x}, {y}) outside {}×{}",
                self.nx, self.ny
            ))
        })?;
        self.cells[i] = Some(unit);
        Ok(())
    }

    /// Returns a reference to the geologic unit at grid position (x, y), if
    /// any. Positions outside the grid return `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let grid = GeologicGrid::new(3, 3, 5.0);
    /// assert!(grid.get(0, 0).is_none());
    /// assert!(grid.get(7, 0).is_none()); // outside
    /// ```
    #[must_use]
    pub fn get(&self, x: usize, y: usize) -> Option<&GeologicUnit> {
        self.cells.get(self.index(x, y)?)?.as_ref()
    }

    /// Fills every cell in the grid with the given geologic unit.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let mut grid = GeologicGrid::new(2, 2, 1.0);
    /// let unit = GeologicUnit { name: "Shale".into(), rock_type: "sedimentary".into(), age_ma: 100.0 };
    /// grid.fill(unit);
    /// assert!(grid.get(0, 0).is_some());
    /// assert!(grid.get(1, 1).is_some());
    /// ```
    pub fn fill(&mut self, unit: GeologicUnit) {
        for cell in &mut self.cells {
            *cell = Some(unit.clone());
        }
    }
}

/// A horizontal geologic layer within a stratigraphic column.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mut col = StratigraphicColumn::new();
/// col.add_layer("Limestone".into(), 10.0, "carbonate".into());
/// let layer = col.layer_at_depth(5.0).unwrap();
/// assert_eq!(layer.name, "Limestone");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeologicLayer {
    pub name: String,
    pub thickness_m: f64,
    pub rock_type: String,
    pub depth_top_m: f64,
}

/// An ordered sequence of geologic layers forming a stratigraphic column.
///
/// # Examples
///
/// ```
/// # use khanij::*;
/// let mut col = StratigraphicColumn::new();
/// col.add_layer("Topsoil".into(), 2.0, "soil".into());
/// col.add_layer("Sandstone".into(), 10.0, "clastic".into());
/// assert!((col.total_thickness() - 12.0).abs() < 1e-6);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "StratigraphicColumnRaw")]
pub struct StratigraphicColumn {
    layers: Vec<GeologicLayer>,
}

/// Wire form of [`StratigraphicColumn`]: deserialization rejects invalid
/// thicknesses and recomputes each `depth_top_m` from the layers above.
#[derive(Deserialize)]
#[serde(rename = "StratigraphicColumn")]
struct StratigraphicColumnRaw {
    layers: Vec<GeologicLayer>,
}

impl TryFrom<StratigraphicColumnRaw> for StratigraphicColumn {
    type Error = crate::KhanijError;

    fn try_from(raw: StratigraphicColumnRaw) -> Result<Self, Self::Error> {
        let mut col = Self::new();
        for layer in raw.layers {
            col.try_add_layer(layer.name, layer.thickness_m, layer.rock_type)?;
        }
        Ok(col)
    }
}

impl StratigraphicColumn {
    /// Creates a new empty stratigraphic column.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let col = StratigraphicColumn::new();
    /// assert!((col.total_thickness()).abs() < 1e-6);
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self { layers: Vec::new() }
    }

    /// Adds a layer to the column. The layer's `depth_top_m` is set automatically
    /// based on the current total thickness.
    ///
    /// A negative or non-finite thickness is ignored (and logged at `warn`
    /// level) so it cannot corrupt the depths of later layers; use
    /// [`StratigraphicColumn::try_add_layer`] to detect it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let mut col = StratigraphicColumn::new();
    /// col.add_layer("Shale".into(), 8.0, "mudrock".into());
    /// assert!((col.total_thickness() - 8.0).abs() < 1e-6);
    /// ```
    pub fn add_layer(&mut self, name: String, thickness_m: f64, rock_type: String) {
        if let Err(e) = self.try_add_layer(name, thickness_m, rock_type) {
            tracing::warn!(%e, "StratigraphicColumn::add_layer ignored a layer");
        }
    }

    /// Adds a layer to the column, or returns an error if `thickness_m` is
    /// negative or not finite.
    ///
    /// # Errors
    ///
    /// [`KhanijError::ComputationError`](crate::KhanijError::ComputationError)
    /// for an invalid thickness.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let mut col = StratigraphicColumn::new();
    /// assert!(col.try_add_layer("Shale".into(), 8.0, "mudrock".into()).is_ok());
    /// assert!(col.try_add_layer("Bad".into(), f64::NAN, "?".into()).is_err());
    /// assert_eq!(col.layers().len(), 1);
    /// ```
    pub fn try_add_layer(
        &mut self,
        name: String,
        thickness_m: f64,
        rock_type: String,
    ) -> crate::Result<()> {
        if !(thickness_m >= 0.0 && thickness_m.is_finite()) {
            return Err(crate::KhanijError::ComputationError(format!(
                "layer {name:?} thickness {thickness_m} must be finite and >= 0"
            )));
        }
        let depth_top_m = self.total_thickness();
        self.layers.push(GeologicLayer {
            name,
            thickness_m,
            rock_type,
            depth_top_m,
        });
        Ok(())
    }

    /// The layers from top to bottom.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let mut col = StratigraphicColumn::new();
    /// col.add_layer("A".into(), 5.0, "sand".into());
    /// assert_eq!(col.layers()[0].name, "A");
    /// ```
    #[must_use]
    pub fn layers(&self) -> &[GeologicLayer] {
        &self.layers
    }

    /// Returns the total thickness of all layers in the column.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let mut col = StratigraphicColumn::new();
    /// col.add_layer("A".into(), 5.0, "sand".into());
    /// col.add_layer("B".into(), 10.0, "clay".into());
    /// assert!((col.total_thickness() - 15.0).abs() < 1e-6);
    /// ```
    #[must_use]
    pub fn total_thickness(&self) -> f64 {
        self.layers
            .last()
            .map_or(0.0, |l| l.depth_top_m + l.thickness_m)
    }

    /// Returns a reference to the layer at the given depth, if any.
    ///
    /// # Examples
    ///
    /// ```
    /// # use khanij::*;
    /// let mut col = StratigraphicColumn::new();
    /// col.add_layer("Topsoil".into(), 2.0, "soil".into());
    /// col.add_layer("Bedrock".into(), 20.0, "granite".into());
    /// assert_eq!(col.layer_at_depth(1.0).unwrap().name, "Topsoil");
    /// assert_eq!(col.layer_at_depth(10.0).unwrap().name, "Bedrock");
    /// assert!(col.layer_at_depth(25.0).is_none());
    /// ```
    #[must_use]
    pub fn layer_at_depth(&self, depth_m: f64) -> Option<&GeologicLayer> {
        // Layers are contiguous and sorted by depth: binary search for the
        // last layer whose top is at or above `depth_m`, skipping any
        // zero-thickness layers that share its top.
        let i = self.layers.partition_point(|l| l.depth_top_m <= depth_m);
        let layer = self.layers.get(i.checked_sub(1)?)?;
        (depth_m >= layer.depth_top_m && depth_m < layer.depth_top_m + layer.thickness_m)
            .then_some(layer)
    }
}

impl Default for StratigraphicColumn {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_unit(name: &str) -> GeologicUnit {
        GeologicUnit {
            name: name.to_string(),
            rock_type: "granite".to_string(),
            age_ma: 250.0,
        }
    }

    #[test]
    fn grid_creation() {
        let grid = GeologicGrid::new(4, 3, 10.0);
        assert_eq!(grid.nx, 4);
        assert_eq!(grid.ny, 3);
        assert_eq!(grid.cell_size_m, 10.0);
        assert!(grid.get(0, 0).is_none());
    }

    #[test]
    fn grid_set_and_get() {
        let mut grid = GeologicGrid::new(5, 5, 1.0);
        let unit = sample_unit("Basalt Flow");
        grid.set(2, 3, unit.clone());
        let retrieved = grid.get(2, 3).unwrap();
        assert_eq!(retrieved, &unit);
    }

    #[test]
    fn grid_get_empty_cell() {
        let grid = GeologicGrid::new(3, 3, 5.0);
        assert!(grid.get(1, 1).is_none());
    }

    #[test]
    fn grid_fill() {
        let mut grid = GeologicGrid::new(2, 2, 1.0);
        let unit = sample_unit("Sandstone");
        grid.fill(unit.clone());
        for y in 0..2 {
            for x in 0..2 {
                assert_eq!(grid.get(x, y).unwrap(), &unit);
            }
        }
    }

    #[test]
    fn grid_set_out_of_bounds_is_ignored() {
        let mut grid = GeologicGrid::new(3, 3, 1.0);
        grid.set(5, 0, sample_unit("oob"));
        assert!(grid.try_set(5, 0, sample_unit("oob")).is_err());
        assert!((0..3).all(|y| (0..3).all(|x| grid.get(x, y).is_none())));
    }

    #[test]
    fn grid_get_out_of_bounds_is_none() {
        let grid = GeologicGrid::new(3, 3, 1.0);
        assert!(grid.get(0, 10).is_none());
        assert!(grid.get(usize::MAX, usize::MAX).is_none());
    }

    #[test]
    fn grid_survives_mutated_dimensions() {
        // 1.1.0 indexed past the end (panic) after nx/ny were changed.
        let mut grid = GeologicGrid::new(3, 3, 1.0);
        grid.nx = 10;
        assert!(grid.get(9, 2).is_none());
        assert!(grid.try_set(9, 2, sample_unit("x")).is_err());
    }

    #[test]
    fn grid_size_overflow() {
        assert!(GeologicGrid::try_new(usize::MAX, 3, 1.0).is_none());
        // Representable count but too many bytes for the allocator
        assert!(GeologicGrid::try_new(usize::MAX, 1, 1.0).is_none());
        assert!(GeologicGrid::try_new(1 << 40, 1 << 20, 1.0).is_none());
        let g = GeologicGrid::new(usize::MAX, 3, 1.0);
        assert_eq!((g.nx, g.ny), (0, 0));
    }

    #[test]
    fn grid_deserialize_validates_cell_count() {
        let bad = r#"{"nx":10,"ny":10,"cell_size_m":1.0,"cells":[]}"#;
        assert!(serde_json::from_str::<GeologicGrid>(bad).is_err());
        let mut grid = GeologicGrid::new(2, 2, 5.0);
        grid.set(1, 0, sample_unit("Gneiss"));
        let json = serde_json::to_string(&grid).unwrap();
        let back: GeologicGrid = serde_json::from_str(&json).unwrap();
        assert_eq!(back.get(1, 0), grid.get(1, 0));
        assert_eq!((back.nx, back.ny), (2, 2));
    }

    #[test]
    fn dip_direction_wraps_negative_strike() {
        // 1.1.0 used `%`, so strike −100 gave −10.
        for (strike, dir) in [
            (-100.0, 350.0),
            (-180.0, 270.0),
            (270.0, 0.0),
            (720.0, 90.0),
        ] {
            let sd = StrikeDip {
                strike_deg: strike,
                dip_deg: 30.0,
            };
            assert!(
                (sd.dip_direction() - dir).abs() < 1e-9,
                "{strike} -> {}",
                sd.dip_direction()
            );
        }
        let tiny = StrikeDip {
            strike_deg: -90.0 - 1e-15,
            dip_deg: 10.0,
        };
        let d = tiny.dip_direction();
        assert!((0.0..360.0).contains(&d), "{d}");
    }

    #[test]
    fn column_rejects_bad_thickness_and_recomputes_depths() {
        let mut col = StratigraphicColumn::new();
        col.add_layer("A".into(), 5.0, "sand".into());
        col.add_layer("Bad".into(), f64::NAN, "?".into());
        col.add_layer("Neg".into(), -3.0, "?".into());
        col.add_layer("B".into(), 10.0, "clay".into());
        assert_eq!(col.layers().len(), 2);
        assert_eq!(col.layer_at_depth(7.0).unwrap().name, "B");
        // Deserialization ignores stored depth_top_m and rebuilds it
        let json = r#"{"layers":[
            {"name":"A","thickness_m":5.0,"rock_type":"sand","depth_top_m":99.0},
            {"name":"B","thickness_m":10.0,"rock_type":"clay","depth_top_m":-4.0}]}"#;
        let back: StratigraphicColumn = serde_json::from_str(json).unwrap();
        assert_eq!(back.layers()[1].depth_top_m, 5.0);
        let bad =
            r#"{"layers":[{"name":"A","thickness_m":-5.0,"rock_type":"sand","depth_top_m":0.0}]}"#;
        assert!(serde_json::from_str::<StratigraphicColumn>(bad).is_err());
    }

    #[test]
    fn layer_lookup_with_zero_thickness_layers() {
        let mut col = StratigraphicColumn::new();
        col.add_layer("A".into(), 2.0, "sand".into());
        col.add_layer("Hiatus".into(), 0.0, "-".into());
        col.add_layer("B".into(), 3.0, "clay".into());
        assert_eq!(col.layer_at_depth(0.0).unwrap().name, "A");
        assert_eq!(col.layer_at_depth(2.0).unwrap().name, "B");
        assert_eq!(col.layer_at_depth(4.99).unwrap().name, "B");
        assert!(col.layer_at_depth(5.0).is_none());
        assert!(col.layer_at_depth(-1.0).is_none());
        assert!(col.layer_at_depth(f64::NAN).is_none());
    }

    #[test]
    fn grid_types_serde_roundtrip() {
        let layer = GeologicLayer {
            name: "L".into(),
            thickness_m: 1.0,
            rock_type: "r".into(),
            depth_top_m: 0.0,
        };
        let back: GeologicLayer =
            serde_json::from_str(&serde_json::to_string(&layer).unwrap()).unwrap();
        assert_eq!(back, layer);
        let mut col = StratigraphicColumn::new();
        col.add_layer("A".into(), 5.0, "sand".into());
        col.add_layer("B".into(), 2.5, "clay".into());
        let back: StratigraphicColumn =
            serde_json::from_str(&serde_json::to_string(&col).unwrap()).unwrap();
        assert_eq!(back.layers(), col.layers());
    }

    #[test]
    fn strike_dip_direction() {
        let sd = StrikeDip {
            strike_deg: 45.0,
            dip_deg: 30.0,
        };
        assert!((sd.dip_direction() - 135.0).abs() < f64::EPSILON);
    }

    #[test]
    fn strike_dip_wraps_around() {
        let sd = StrikeDip {
            strike_deg: 300.0,
            dip_deg: 60.0,
        };
        assert!((sd.dip_direction() - 30.0).abs() < f64::EPSILON);
    }

    #[test]
    fn column_construction_and_thickness() {
        let mut col = StratigraphicColumn::new();
        col.add_layer("Topsoil".into(), 2.0, "soil".into());
        col.add_layer("Limestone".into(), 15.0, "carbonate".into());
        col.add_layer("Shale".into(), 8.0, "mudrock".into());
        assert!((col.total_thickness() - 25.0).abs() < f64::EPSILON);
        assert_eq!(col.layers.len(), 3);
    }

    #[test]
    fn column_layer_at_depth() {
        let mut col = StratigraphicColumn::new();
        col.add_layer("Topsoil".into(), 2.0, "soil".into());
        col.add_layer("Limestone".into(), 15.0, "carbonate".into());
        col.add_layer("Shale".into(), 8.0, "mudrock".into());

        let layer = col.layer_at_depth(0.5).unwrap();
        assert_eq!(layer.name, "Topsoil");

        let layer = col.layer_at_depth(10.0).unwrap();
        assert_eq!(layer.name, "Limestone");

        let layer = col.layer_at_depth(20.0).unwrap();
        assert_eq!(layer.name, "Shale");

        assert!(col.layer_at_depth(25.0).is_none());
    }

    #[test]
    fn column_default() {
        let col = StratigraphicColumn::default();
        assert!((col.total_thickness() - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn geologic_unit_serde_roundtrip() {
        let unit = sample_unit("Gneiss");
        let json = serde_json::to_string(&unit).unwrap();
        let deserialized: GeologicUnit = serde_json::from_str(&json).unwrap();
        assert_eq!(unit, deserialized);
    }
}
