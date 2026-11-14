# Seed a bounded pinhole-height comparison

## Question

How do a fixed range assumption and optional measured-range input change height-estimation error and coverage in a finite authored geometry fixture?

## Deliverable

A dependency-free Rust comparison of `fixed-range` and `median-depth` on eight public scenes, a separate reference evaluator, deterministic complete-population artifacts, tests, and pinned build configuration.

## Scope

Observations contain an authored silhouette height in pixels, a vertical focal length in pixels and optional depth samples in millimeters. The estimators do not read images or operate a camera. The fixture has no hidden evaluation split or learned model. Depth samples and reference dimensions are authored, not physical measurements. Real calibration, capture, uncertainty and plant research are roadmap work.

The fixed-range arm intentionally uses one shared 2000 mm range. Both arms use the same pinhole equation and rounding, and both receive the same public observation. The depth arm uses the median of a bounded valid odd-sized sample set or abstains. This difference is the named experimental factor.
