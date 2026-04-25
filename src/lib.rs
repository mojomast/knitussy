use serde::{Deserialize, Serialize};
use std::fmt;

/// Measurement units accepted by the pattern generator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    Cm,
    Inch,
}

impl Unit {
    pub fn to_inches(self, value: f32) -> f32 {
        match self {
            Unit::Cm => value / 2.54,
            Unit::Inch => value,
        }
    }
}

/// Stitch and row density, always stored per inch.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Gauge {
    pub stitches_per_inch: f32,
    pub rows_per_inch: f32,
}

impl Gauge {
    pub fn new(stitches_per_inch: f32, rows_per_inch: f32) -> Result<Self, KnitError> {
        if stitches_per_inch <= 0.0 || rows_per_inch <= 0.0 {
            return Err(KnitError::InvalidGauge);
        }
        Ok(Self {
            stitches_per_inch,
            rows_per_inch,
        })
    }

    pub fn from_10cm(stitches: f32, rows: f32) -> Result<Self, KnitError> {
        Self::new(stitches / (10.0 / 2.54), rows / (10.0 / 2.54))
    }

    pub fn stitches_for(&self, length: f32, unit: Unit) -> u32 {
        (unit.to_inches(length) * self.stitches_per_inch)
            .round()
            .max(0.0) as u32
    }

    pub fn rows_for(&self, length: f32, unit: Unit) -> u32 {
        (unit.to_inches(length) * self.rows_per_inch)
            .round()
            .max(0.0) as u32
    }
}

/// A coarse topological target. The math is deliberately small and auditable for pattern drafting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShapeKind {
    OpenPanel,
    Tube,
    Sphere,
    Torus,
    Sweater,
}

impl fmt::Display for ShapeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            ShapeKind::OpenPanel => "open panel",
            ShapeKind::Tube => "tube",
            ShapeKind::Sphere => "sphere-like closed cap",
            ShapeKind::Torus => "torus / donut",
            ShapeKind::Sweater => "sweater topology",
        };
        f.write_str(name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Topology {
    pub shape: ShapeKind,
    pub orientable: bool,
    pub genus: i32,
    pub boundary_components: i32,
    pub euler_characteristic: i32,
}

impl Topology {
    /// Euler characteristic for orientable compact surfaces with boundary: χ = 2 - 2g - b.
    pub fn classify(shape: ShapeKind) -> Self {
        let (genus, boundary_components) = match shape {
            ShapeKind::OpenPanel => (0, 1),
            ShapeKind::Tube => (0, 2),
            ShapeKind::Sphere => (0, 0),
            ShapeKind::Torus => (1, 0),
            ShapeKind::Sweater => (0, 4), // hem, neck, two sleeves: sphere with four holes removed
        };
        Self::from_parts(shape, genus, boundary_components)
    }

    pub fn from_parts(shape: ShapeKind, genus: i32, boundary_components: i32) -> Self {
        Self {
            shape,
            orientable: true,
            genus,
            boundary_components,
            euler_characteristic: 2 - 2 * genus - boundary_components,
        }
    }

    pub fn description(&self) -> String {
        format!(
            "{}: genus {}, {} opening(s), Euler characteristic χ={}",
            self.shape, self.genus, self.boundary_components, self.euler_characteristic
        )
    }
}

/// Curvature interpretation for shaping instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurvatureKind {
    Flat,
    Positive,
    Negative,
}

impl fmt::Display for CurvatureKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CurvatureKind::Flat => f.write_str("flat"),
            CurvatureKind::Positive => f.write_str("positive / dome-like"),
            CurvatureKind::Negative => f.write_str("negative / saddle-like"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Dimensions {
    pub circumference: f32,
    pub height: f32,
    pub unit: Unit,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatternRow {
    pub row: u32,
    pub stitch_count: u32,
    pub action: RowAction,
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RowAction {
    KnitEven,
    Increase(u32),
    Decrease(u32),
}

impl fmt::Display for RowAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RowAction::KnitEven => f.write_str("work even"),
            RowAction::Increase(n) => write!(f, "increase {} stitch(es) evenly", n),
            RowAction::Decrease(n) => write!(f, "decrease {} stitch(es) evenly", n),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatternPlan {
    pub shape: ShapeKind,
    pub gauge: Gauge,
    pub dimensions: Dimensions,
    pub topology: Topology,
    pub curvature: CurvatureKind,
    pub cast_on: u32,
    pub rows: Vec<PatternRow>,
    pub warnings: Vec<String>,
}

impl PatternPlan {
    pub fn render_text(&self) -> String {
        let mut out = String::new();
        out.push_str("Knit topology pattern\n");
        out.push_str(&format!("Shape: {}\n", self.shape));
        out.push_str(&format!("Topology: {}\n", self.topology.description()));
        out.push_str(&format!("Curvature: {}\n", self.curvature));
        out.push_str(&format!(
            "Gauge: {:.2} sts/in, {:.2} rows/in\n",
            self.gauge.stitches_per_inch, self.gauge.rows_per_inch
        ));
        out.push_str(&format!("Cast on: {} stitches\n\n", self.cast_on));
        out.push_str("ASCII topology map:\n");
        out.push_str(&ascii_topology_map(self.shape));
        out.push('\n');
        out.push_str("Instructions:\n");
        for row in &self.rows {
            out.push_str(&format!(
                "Row {:>3}: {:>4} sts — {}. {}\n",
                row.row, row.stitch_count, row.action, row.note
            ));
        }
        if !self.warnings.is_empty() {
            out.push_str("\nWarnings:\n");
            for warning in &self.warnings {
                out.push_str(&format!("- {}\n", warning));
            }
        }
        out
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnitError {
    InvalidGauge,
    InvalidDimensions,
    TooFewRows,
}

impl fmt::Display for KnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KnitError::InvalidGauge => f.write_str("gauge must be positive"),
            KnitError::InvalidDimensions => f.write_str("dimensions must be positive"),
            KnitError::TooFewRows => f.write_str("pattern needs at least two rows"),
        }
    }
}

impl std::error::Error for KnitError {}

/// Generate a compact row-by-row pattern using topology and curvature as drafting constraints.
pub fn generate_pattern(
    shape: ShapeKind,
    gauge: Gauge,
    dimensions: Dimensions,
    rows_override: Option<u32>,
) -> Result<PatternPlan, KnitError> {
    if dimensions.circumference <= 0.0 || dimensions.height <= 0.0 {
        return Err(KnitError::InvalidDimensions);
    }

    let topology = Topology::classify(shape);
    let cast_on = gauge
        .stitches_for(dimensions.circumference, dimensions.unit)
        .max(4);
    let rows =
        rows_override.unwrap_or_else(|| gauge.rows_for(dimensions.height, dimensions.unit).max(2));
    if rows < 2 {
        return Err(KnitError::TooFewRows);
    }

    let curvature = curvature_for_shape(shape);
    let targets = target_counts(shape, cast_on, rows);
    let pattern_rows = schedule_rows(cast_on, &targets);
    let warnings = warnings_for(&pattern_rows, curvature, cast_on);

    Ok(PatternPlan {
        shape,
        gauge,
        dimensions,
        topology,
        curvature,
        cast_on,
        rows: pattern_rows,
        warnings,
    })
}

pub fn curvature_for_shape(shape: ShapeKind) -> CurvatureKind {
    match shape {
        ShapeKind::OpenPanel | ShapeKind::Tube => CurvatureKind::Flat,
        ShapeKind::Sphere => CurvatureKind::Positive,
        ShapeKind::Torus | ShapeKind::Sweater => CurvatureKind::Negative,
    }
}

fn target_counts(shape: ShapeKind, cast_on: u32, rows: u32) -> Vec<u32> {
    (1..=rows)
        .map(|row| {
            let t = if rows == 1 {
                1.0
            } else {
                (row - 1) as f32 / (rows - 1) as f32
            };
            let raw = match shape {
                ShapeKind::OpenPanel | ShapeKind::Tube => cast_on as f32,
                ShapeKind::Sphere => (cast_on as f32 * (1.0 - t.powf(1.7))).max(6.0),
                ShapeKind::Torus => {
                    let wave = (std::f32::consts::TAU * t).sin();
                    cast_on as f32 * (1.0 + 0.22 * wave)
                }
                ShapeKind::Sweater => {
                    let yoke_growth = if t < 0.35 { t / 0.35 } else { 1.0 };
                    cast_on as f32 * (0.72 + 0.38 * yoke_growth)
                }
            };
            raw.round().max(1.0) as u32
        })
        .collect()
}

pub fn schedule_rows(cast_on: u32, target_counts: &[u32]) -> Vec<PatternRow> {
    let mut last = cast_on;
    target_counts
        .iter()
        .enumerate()
        .map(|(idx, &target)| {
            let action = match target.cmp(&last) {
                std::cmp::Ordering::Greater => RowAction::Increase(target - last),
                std::cmp::Ordering::Less => RowAction::Decrease(last - target),
                std::cmp::Ordering::Equal => RowAction::KnitEven,
            };
            let note = match action {
                RowAction::KnitEven => "maintains zero local curvature".to_string(),
                RowAction::Increase(n) => {
                    format!("adds positive area; place every ~{} sts", spacing(last, n))
                }
                RowAction::Decrease(n) => {
                    format!("removes area; place every ~{} sts", spacing(last, n))
                }
            };
            last = target;
            PatternRow {
                row: idx as u32 + 1,
                stitch_count: target,
                action,
                note,
            }
        })
        .collect()
}

fn spacing(stitches: u32, changes: u32) -> u32 {
    if changes == 0 {
        stitches.max(1)
    } else {
        (stitches / changes).max(1)
    }
}

fn warnings_for(rows: &[PatternRow], curvature: CurvatureKind, cast_on: u32) -> Vec<String> {
    let mut warnings = Vec::new();
    let threshold = ((cast_on as f32) * 0.18).ceil() as u32;
    for row in rows {
        let changes = match row.action {
            RowAction::Increase(n) | RowAction::Decrease(n) => n,
            RowAction::KnitEven => 0,
        };
        if changes > threshold.max(3) {
            warnings.push(format!(
                "Row {} changes {} stitches; high curvature may pucker or ruffle.",
                row.row, changes
            ));
        }
    }
    if curvature == CurvatureKind::Negative {
        warnings.push("Negative curvature shapes often need blocking, short rows, or seaming to stabilize saddles/openings.".to_string());
    }
    warnings
}

pub fn ascii_topology_map(shape: ShapeKind) -> &'static str {
    match shape {
        ShapeKind::OpenPanel => "+----------+\n| flat 2D  |\n| panel    |\n+----------+\n",
        ShapeKind::Tube => "  ______\n /      \\\n|        |\n|        |\n \\______/\n",
        ShapeKind::Sphere => "   .-''''-.\n .'  cap   '.\n(  closes   )\n '.      .'\n   '-..-'\n",
        ShapeKind::Torus => "   _______\n /  ___  \\\n|  /   \\  |\n|  \\___/  |\n \\_______/\n",
        ShapeKind::Sweater => " neck\n  ()\n /||\\  sleeves\n/ || \\\n  ||\n hem\n",
    }
}

pub fn parse_shape(s: &str) -> Option<ShapeKind> {
    match s.trim().to_ascii_lowercase().as_str() {
        "panel" | "open" | "open-panel" | "open_panel" => Some(ShapeKind::OpenPanel),
        "tube" | "cowl" | "sock" => Some(ShapeKind::Tube),
        "sphere" | "hat" | "cap" => Some(ShapeKind::Sphere),
        "torus" | "donut" | "doughnut" => Some(ShapeKind::Torus),
        "sweater" | "jumper" => Some(ShapeKind::Sweater),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gauge() -> Gauge {
        Gauge::new(5.0, 7.0).unwrap()
    }

    #[test]
    fn gauge_converts_inches_to_stitches() {
        assert_eq!(gauge().stitches_for(10.0, Unit::Inch), 50);
    }

    #[test]
    fn gauge_converts_cm_to_rows() {
        assert_eq!(gauge().rows_for(10.0, Unit::Cm), 28);
    }

    #[test]
    fn gauge_from_10cm_is_per_inch() {
        let g = Gauge::from_10cm(20.0, 28.0).unwrap();
        assert!((g.stitches_per_inch - 5.08).abs() < 0.02);
    }

    #[test]
    fn invalid_gauge_fails() {
        assert_eq!(Gauge::new(0.0, 4.0), Err(KnitError::InvalidGauge));
    }

    #[test]
    fn topology_euler_values_match_known_shapes() {
        assert_eq!(
            Topology::classify(ShapeKind::Sphere).euler_characteristic,
            2
        );
        assert_eq!(Topology::classify(ShapeKind::Torus).euler_characteristic, 0);
        assert_eq!(Topology::classify(ShapeKind::Tube).euler_characteristic, 0);
        assert_eq!(
            Topology::classify(ShapeKind::Sweater).euler_characteristic,
            -2
        );
    }

    #[test]
    fn topology_description_mentions_genus_and_euler() {
        let d = Topology::classify(ShapeKind::Torus).description();
        assert!(d.contains("genus 1"));
        assert!(d.contains("χ=0"));
    }

    #[test]
    fn curvature_matches_shape_family() {
        assert_eq!(
            curvature_for_shape(ShapeKind::Sphere),
            CurvatureKind::Positive
        );
        assert_eq!(
            curvature_for_shape(ShapeKind::OpenPanel),
            CurvatureKind::Flat
        );
        assert_eq!(
            curvature_for_shape(ShapeKind::Sweater),
            CurvatureKind::Negative
        );
    }

    #[test]
    fn schedule_detects_increases_and_decreases() {
        let rows = schedule_rows(10, &[12, 12, 8]);
        assert_eq!(rows[0].action, RowAction::Increase(2));
        assert_eq!(rows[1].action, RowAction::KnitEven);
        assert_eq!(rows[2].action, RowAction::Decrease(4));
    }

    #[test]
    fn sphere_pattern_decreases_toward_crown() {
        let plan = generate_pattern(
            ShapeKind::Sphere,
            gauge(),
            Dimensions {
                circumference: 20.0,
                height: 8.0,
                unit: Unit::Inch,
            },
            Some(8),
        )
        .unwrap();
        assert_eq!(plan.cast_on, 100);
        assert!(plan.rows.last().unwrap().stitch_count < plan.cast_on);
        assert!(plan
            .rows
            .iter()
            .any(|r| matches!(r.action, RowAction::Decrease(_))));
    }

    #[test]
    fn tube_pattern_stays_even() {
        let plan = generate_pattern(
            ShapeKind::Tube,
            gauge(),
            Dimensions {
                circumference: 12.0,
                height: 5.0,
                unit: Unit::Inch,
            },
            Some(5),
        )
        .unwrap();
        assert!(plan.rows.iter().all(|r| r.action == RowAction::KnitEven));
    }

    #[test]
    fn torus_pattern_has_both_increase_and_decrease() {
        let plan = generate_pattern(
            ShapeKind::Torus,
            gauge(),
            Dimensions {
                circumference: 16.0,
                height: 4.0,
                unit: Unit::Inch,
            },
            Some(12),
        )
        .unwrap();
        assert!(plan
            .rows
            .iter()
            .any(|r| matches!(r.action, RowAction::Increase(_))));
        assert!(plan
            .rows
            .iter()
            .any(|r| matches!(r.action, RowAction::Decrease(_))));
    }

    #[test]
    fn generated_text_contains_map_and_instructions() {
        let plan = generate_pattern(
            ShapeKind::OpenPanel,
            gauge(),
            Dimensions {
                circumference: 6.0,
                height: 2.0,
                unit: Unit::Inch,
            },
            Some(2),
        )
        .unwrap();
        let text = plan.render_text();
        assert!(text.contains("ASCII topology map"));
        assert!(text.contains("Instructions"));
    }

    #[test]
    fn parse_shape_accepts_aliases() {
        assert_eq!(parse_shape("hat"), Some(ShapeKind::Sphere));
        assert_eq!(parse_shape("sock"), Some(ShapeKind::Tube));
        assert_eq!(parse_shape("doughnut"), Some(ShapeKind::Torus));
        assert_eq!(parse_shape("unknown"), None);
    }
}
