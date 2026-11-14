//! Public authored values; no images, sensors, hidden split or measured truth.

use crate::{Observation, Scene, Suite};

pub fn pinhole_heights() -> Suite {
    fn scene(
        id: &str,
        condition: &str,
        pixels: u32,
        focal: u32,
        depth: Option<Vec<u32>>,
        reference: u64,
    ) -> Scene {
        Scene {
            id: id.into(),
            condition: condition.into(),
            observation: Observation {
                pixel_height_px: pixels,
                focal_y_px: focal,
                depth_samples_mm: depth,
            },
            reference_height_mm: reference,
        }
    }
    Suite {
        id: "authored-pinhole-height-v1".into(),
        nominal_range_mm: 2000,
        tolerance_mm: 10,
        scenes: vec![
            scene(
                "near-clean",
                "range-shift",
                200,
                1000,
                Some(vec![990, 1000, 1010]),
                200,
            ),
            scene(
                "far-clean",
                "range-shift",
                100,
                1000,
                Some(vec![2990, 3000, 3010]),
                300,
            ),
            scene(
                "nominal-clean",
                "nominal",
                100,
                1000,
                Some(vec![1990, 2000, 2010]),
                200,
            ),
            scene(
                "depth-outlier",
                "admitted-outlier",
                120,
                1000,
                Some(vec![2500, 2510, 9000]),
                300,
            ),
            scene("missing-depth", "missing-depth", 150, 1000, None, 300),
            scene(
                "invalid-depth",
                "invalid-depth",
                150,
                1000,
                Some(vec![0, 2000, 2000]),
                300,
            ),
            scene(
                "occluded-height",
                "partial-silhouette",
                60,
                1000,
                Some(vec![2000, 2000, 2000]),
                200,
            ),
            scene(
                "invalid-focal",
                "invalid-calibration",
                100,
                0,
                Some(vec![2000, 2000, 2000]),
                200,
            ),
        ],
    }
}
