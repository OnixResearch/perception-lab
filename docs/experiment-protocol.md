# Experiment protocol

## Question and changed factor

Compare one fixed nominal range with optional median depth while preserving the same projected height, focal length, scene ordering, reference heights, rounding and scoring. The fixture is public authored development material; it has no train/validation/test claim.

The policies are small deterministic geometry functions. Neither processes RGB images. The initial fixtures measure integer height-estimation mechanics, not a real RGB versus RGB-D model comparison.

## Inputs and bounds

- At most 64 scenes, each with a unique 1–64 byte ASCII alphanumeric/hyphen/underscore ID.
- Nonempty bounded suite and condition labels; authored references of 1–100000000 mm.
- Shared nominal range of 1–10000 mm; authored tolerance 10 mm, bounded by 100000000 mm.
- Valid pixel height and vertical focal length are 1–10000 pixels.
- A consumed depth list contains an odd 1–9 samples, each 1–10000 mm.

Invalid observations are retained and cause row-level abstention. Invalid suite metadata or references reject the experiment before publication. Geometry validation precedes depth validation. Fixed-range ignores depth fields because it does not consume them. Median-depth rejects the entire invalid list rather than silently deleting invalid samples.

The estimates use `(pixel_height * range + focal_y / 2) / focal_y`, with unsigned integer division. This is nearest-integer millimeter rounding with ties upward. All products and sums are `u64`; declared per-observation bounds cap the projection numerator at 100000000 and its rounding term at 5000. A valid projected height can round to zero; this is a numerical estimate, not a fabricated missing-value marker.

## Reference and metric meanings

References are authored separately and passed to the evaluator after estimation. They are included in the public run input for audit, so the API separation supplies no malicious-plugin isolation. Real reference instruments, dimensional uncertainty and calibration need their own evidence.

| Field | Meaning |
| --- | --- |
| `estimated / planned` | Full-population coverage |
| `abstained` | Count of missing-depth, invalid-depth or invalid-geometry outcomes |
| `within_tolerance.count / denominator` | Estimates within the authored tolerance divided by all planned scenes; abstentions do not satisfy it |
| `answered_error.absolute_error_sum_mm / count` | Error numerator and denominator for that arm's returned estimates |
| `common_error.absolute_error_sum_mm / count` | Error numerator on the identical `common_scene_ids` cohort for both arms |
| `confidence: null` | Confidence is not estimated or calibrated |
| `physical_latency_ms: null` | Physical timing was not measured |

Sums of zero with counts of zero do not denote perfect estimation. Divide only when count is positive; otherwise the mean is unavailable. The common cohort is selected by both policies' ability to answer and is not representative of every scene. Full-population coverage and every failure remain adjacent to it.

## Retained outputs

`inputs.json` retains all observations, references, configured limits and labels. `results.json` retains every row, outcome and metric population. `summary.md` explains limits and includes the complete outcome table. The empty `COMPLETE` file is created last. Existing output directories are refused, and partial publication without the marker must remain incomplete.

Deterministic repeated byte output qualifies this fixture's local publication behavior. It does not qualify sensor repeatability, real capture replay, physical reproducibility, or statistical replication. Future physical comparisons need independently repeated acquisition sessions, frozen calibration and analysis choices, and declared uncertainty.

## First physical extension

Acquire known objects before plants. Bind synchronized RGB/depth bytes, units, calibration, lens/pose/exposure, missing samples, manual reference procedure and object/session identity. Split by object/session before deriving crops and frames; establish actual geometric and modality baselines. Keep synthetic missingness/corruption separate from observed sensor failures. Record acquisition, reference labeling, preprocessing and inference costs separately.
