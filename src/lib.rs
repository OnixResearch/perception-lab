//! Pure bounded geometry estimators and separate reference-error evaluation.
//! No camera, image decoding, learned model, process, clock or filesystem effects.

use std::collections::BTreeSet;

pub mod fixture;

pub const MAX_SCENES: usize = 64;
pub const MAX_PIXEL_VALUE: u32 = 10_000;
pub const MAX_RANGE_MM: u32 = 10_000;
pub const MAX_DEPTH_SAMPLES: usize = 9;
pub const MAX_REFERENCE_HEIGHT_MM: u64 = 100_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub pixel_height_px: u32,
    pub focal_y_px: u32,
    pub depth_samples_mm: Option<Vec<u32>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scene {
    pub id: String,
    pub condition: String,
    pub observation: Observation,
    /// Authored evaluator-only reference, never an estimator argument.
    pub reference_height_mm: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suite {
    pub id: String,
    pub nominal_range_mm: u32,
    pub tolerance_mm: u64,
    pub scenes: Vec<Scene>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    FixedRange,
    MedianDepth,
}

impl Policy {
    pub fn name(self) -> &'static str {
        match self {
            Self::FixedRange => "fixed-range",
            Self::MedianDepth => "median-depth",
        }
    }

    pub fn all() -> [Self; 2] {
        [Self::FixedRange, Self::MedianDepth]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abstention {
    InvalidGeometry,
    InvalidNominalRange,
    MissingDepth,
    InvalidDepth,
}

impl Abstention {
    pub fn name(self) -> &'static str {
        match self {
            Self::InvalidGeometry => "invalid-geometry",
            Self::InvalidNominalRange => "invalid-nominal-range",
            Self::MissingDepth => "missing-depth",
            Self::InvalidDepth => "invalid-depth",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Estimate {
    pub height_mm: u64,
    pub used_range_mm: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Estimated(Estimate),
    Abstained(Abstention),
}

impl Outcome {
    pub fn estimate(self) -> Option<Estimate> {
        match self {
            Self::Estimated(value) => Some(value),
            Self::Abstained(_) => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Estimated(_) => "estimated",
            Self::Abstained(reason) => reason.name(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub scene_id: String,
    pub outcome: Outcome,
    pub reference_height_mm: u64,
    pub absolute_error_mm: Option<u64>,
    pub within_tolerance: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmResult {
    pub policy: Policy,
    pub planned: usize,
    pub estimated: usize,
    pub abstained: usize,
    pub within_tolerance: usize,
    /// Numerator over this arm's estimated rows; denominator is `estimated`.
    pub absolute_error_sum_mm: u64,
    /// Numerator over `Comparison::common_scene_ids`, shared by both arms.
    pub common_absolute_error_sum_mm: u64,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    pub common_scene_ids: Vec<String>,
    pub arms: Vec<ArmResult>,
}

fn valid_label(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
}

/// Validate suite metadata and reference bounds, retaining invalid observations.
pub fn validate(suite: &Suite) -> Result<(), String> {
    if !valid_label(&suite.id) || suite.scenes.is_empty() || suite.scenes.len() > MAX_SCENES {
        return Err("suite requires a bounded ID and 1..=64 scenes".into());
    }
    if !(1..=MAX_RANGE_MM).contains(&suite.nominal_range_mm)
        || suite.tolerance_mm > MAX_REFERENCE_HEIGHT_MM
    {
        return Err("invalid nominal range or tolerance".into());
    }
    let mut ids = BTreeSet::new();
    for scene in &suite.scenes {
        if !valid_label(&scene.id)
            || !valid_label(&scene.condition)
            || !ids.insert(&scene.id)
            || !(1..=MAX_REFERENCE_HEIGHT_MM).contains(&scene.reference_height_mm)
        {
            return Err("scene IDs must be unique; labels and references must be bounded".into());
        }
    }
    Ok(())
}

/// Estimate from permitted observations only. References and condition labels
/// cannot affect this function. Bounds ensure all arithmetic fits in `u64`.
pub fn estimate(policy: Policy, observed: &Observation, nominal_range_mm: u32) -> Outcome {
    if !(1..=MAX_PIXEL_VALUE).contains(&observed.pixel_height_px)
        || !(1..=MAX_PIXEL_VALUE).contains(&observed.focal_y_px)
    {
        return Outcome::Abstained(Abstention::InvalidGeometry);
    }
    let range = match policy {
        Policy::FixedRange => {
            if !(1..=MAX_RANGE_MM).contains(&nominal_range_mm) {
                return Outcome::Abstained(Abstention::InvalidNominalRange);
            }
            nominal_range_mm
        }
        Policy::MedianDepth => {
            let Some(samples) = &observed.depth_samples_mm else {
                return Outcome::Abstained(Abstention::MissingDepth);
            };
            if samples.is_empty()
                || samples.len() > MAX_DEPTH_SAMPLES
                || samples.len() % 2 == 0
                || samples.iter().any(|v| !(1..=MAX_RANGE_MM).contains(v))
            {
                return Outcome::Abstained(Abstention::InvalidDepth);
            }
            let mut ordered = samples.clone();
            ordered.sort_unstable();
            ordered[ordered.len() / 2]
        }
    };
    let numerator = u64::from(observed.pixel_height_px) * u64::from(range);
    let focal = u64::from(observed.focal_y_px);
    Outcome::Estimated(Estimate {
        height_mm: (numerator + focal / 2) / focal,
        used_range_mm: range,
    })
}

/// Compute observer-side absolute error from a returned estimate and a separate
/// reference. An abstention has no numerical error, not an error of zero.
pub fn absolute_error(outcome: Outcome, reference_height_mm: u64) -> Option<u64> {
    outcome
        .estimate()
        .map(|value| value.height_mm.abs_diff(reference_height_mm))
}

pub fn compare(suite: &Suite) -> Result<Comparison, String> {
    validate(suite)?;
    let mut arms = Vec::new();
    for policy in Policy::all() {
        let rows: Vec<_> = suite
            .scenes
            .iter()
            .map(|scene| {
                let outcome = estimate(policy, &scene.observation, suite.nominal_range_mm);
                let error = absolute_error(outcome, scene.reference_height_mm);
                Row {
                    scene_id: scene.id.clone(),
                    outcome,
                    reference_height_mm: scene.reference_height_mm,
                    absolute_error_mm: error,
                    within_tolerance: error.is_some_and(|v| v <= suite.tolerance_mm),
                }
            })
            .collect();
        let estimated = rows
            .iter()
            .filter(|r| r.outcome.estimate().is_some())
            .count();
        arms.push(ArmResult {
            policy,
            planned: rows.len(),
            estimated,
            abstained: rows.len() - estimated,
            within_tolerance: rows.iter().filter(|r| r.within_tolerance).count(),
            absolute_error_sum_mm: rows.iter().filter_map(|r| r.absolute_error_mm).sum(),
            common_absolute_error_sum_mm: 0,
            rows,
        });
    }
    let common_indices: Vec<_> = (0..suite.scenes.len())
        .filter(|i| {
            arms.iter()
                .all(|arm| arm.rows[*i].outcome.estimate().is_some())
        })
        .collect();
    for arm in &mut arms {
        arm.common_absolute_error_sum_mm = common_indices
            .iter()
            .map(|i| {
                arm.rows[*i]
                    .absolute_error_mm
                    .expect("common estimated row")
            })
            .sum();
    }
    Ok(Comparison {
        common_scene_ids: common_indices
            .iter()
            .map(|i| suite.scenes[*i].id.clone())
            .collect(),
        arms,
    })
}
