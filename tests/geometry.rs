use perception_lab::{
    absolute_error, compare, estimate, fixture, validate, Abstention, Estimate, Observation,
    Outcome, Policy, MAX_DEPTH_SAMPLES,
};

fn observation(pixels: u32, focal: u32, depth: Option<Vec<u32>>) -> Observation {
    Observation {
        pixel_height_px: pixels,
        focal_y_px: focal,
        depth_samples_mm: depth,
    }
}

#[test]
fn projection_rounding_scale_and_boundary_are_explicit() {
    let half = estimate(Policy::FixedRange, &observation(1, 2, None), 5);
    assert_eq!(half.estimate().unwrap().height_mm, 3);
    assert_eq!(
        estimate(Policy::FixedRange, &observation(2, 4, None), 5),
        half
    );
    assert_eq!(
        estimate(Policy::FixedRange, &observation(10_000, 1, None), 10_000)
            .estimate()
            .unwrap()
            .height_mm,
        100_000_000
    );
    assert_eq!(
        estimate(Policy::FixedRange, &observation(u32::MAX, 1, None), 10_000),
        Outcome::Abstained(Abstention::InvalidGeometry)
    );
    assert_eq!(
        estimate(Policy::FixedRange, &observation(1, 1, None), 0),
        Outcome::Abstained(Abstention::InvalidNominalRange)
    );
}

#[test]
fn median_resists_one_outlier_without_consulting_reference() {
    let value = observation(120, 1000, Some(vec![9000, 2500, 2510]));
    let result = estimate(Policy::MedianDepth, &value, 2000);
    assert_eq!(
        result,
        Outcome::Estimated(Estimate {
            height_mm: 301,
            used_range_mm: 2510
        })
    );
    assert_eq!(absolute_error(result, 300), Some(1));
    assert_eq!(absolute_error(result, 900), Some(599));
}

#[test]
fn invalid_or_missing_depth_never_becomes_zero_error_or_fallback() {
    for depth in [
        None,
        Some(vec![]),
        Some(vec![1, 2]),
        Some(vec![0]),
        Some(vec![10_001]),
        Some(vec![2000; MAX_DEPTH_SAMPLES + 2]),
    ] {
        let observed = observation(100, 1000, depth.clone());
        let result = estimate(Policy::MedianDepth, &observed, 2000);
        assert_eq!(
            result,
            Outcome::Abstained(if depth.is_none() {
                Abstention::MissingDepth
            } else {
                Abstention::InvalidDepth
            })
        );
        assert_eq!(absolute_error(result, 200), None);
        assert_eq!(
            estimate(Policy::FixedRange, &observed, 2000)
                .estimate()
                .unwrap()
                .height_mm,
            200
        );
    }
}

#[test]
fn invalid_geometry_takes_precedence_over_depth() {
    for (pixels, focal) in [(0, 1000), (100, 0), (10001, 1000), (100, 10001)] {
        for policy in Policy::all() {
            assert_eq!(
                estimate(policy, &observation(pixels, focal, None), 2000),
                Outcome::Abstained(Abstention::InvalidGeometry)
            );
        }
    }
}

#[test]
fn matched_cohort_and_coverage_preserve_hard_scenes() {
    let result = compare(&fixture::pinhole_heights()).unwrap();
    assert_eq!(
        result.common_scene_ids,
        [
            "near-clean",
            "far-clean",
            "nominal-clean",
            "depth-outlier",
            "occluded-height"
        ]
    );
    let fixed = &result.arms[0];
    let depth = &result.arms[1];
    assert_eq!(
        (
            fixed.planned,
            fixed.estimated,
            fixed.abstained,
            fixed.within_tolerance
        ),
        (8, 7, 1, 3)
    );
    assert_eq!(
        (
            depth.planned,
            depth.estimated,
            depth.abstained,
            depth.within_tolerance
        ),
        (8, 5, 3, 4)
    );
    assert_eq!(
        (
            fixed.common_absolute_error_sum_mm,
            depth.common_absolute_error_sum_mm
        ),
        (440, 81)
    );
    for arm in &result.arms {
        assert_eq!(arm.rows.len(), 8);
        assert_eq!(arm.rows[6].absolute_error_mm, Some(80));
        assert!(!arm.rows[7].within_tolerance);
    }
}

#[test]
fn references_change_scores_but_cannot_change_estimates() {
    let original = fixture::pinhole_heights();
    let mut changed = original.clone();
    changed.scenes[0].reference_height_mm = 777;
    changed.scenes[0].condition = "different-label".into();
    let a = compare(&original).unwrap();
    let b = compare(&changed).unwrap();
    for (old, new) in a.arms.iter().zip(&b.arms) {
        assert_eq!(old.rows[0].outcome, new.rows[0].outcome);
        assert_ne!(old.rows[0].absolute_error_mm, new.rows[0].absolute_error_mm);
    }
}

#[test]
fn malformed_suite_rejected_and_no_common_cohort_is_explicit() {
    let mut suite = fixture::pinhole_heights();
    suite.scenes[1].id = suite.scenes[0].id.clone();
    assert!(validate(&suite).is_err());
    suite = fixture::pinhole_heights();
    suite.scenes.retain(|s| s.id == "missing-depth");
    let result = compare(&suite).unwrap();
    assert!(result.common_scene_ids.is_empty());
    assert_eq!(result.arms[1].estimated, 0);
    assert_eq!(result.arms[1].absolute_error_sum_mm, 0);
    assert_eq!(result.arms[0].common_absolute_error_sum_mm, 0);
    suite.scenes[0].reference_height_mm = 0;
    assert!(validate(&suite).is_err());
}
