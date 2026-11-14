# Architecture and boundaries

## Pure experiment and effect shell

The Rust library owns bounded input validation, two geometric estimators, independent reference-error scoring and population aggregation. It has no file, clock, camera, network, model or process effects. The CLI selects a fixture, serializes its inputs/results, and publishes a fresh directory.

`Observation` carries pixel height, focal length and optional depth samples. The estimation function accepts that observation plus an explicit policy and nominal range. `Scene` separately carries identity, condition and evaluator reference height. Neither condition labels nor references are arguments to the estimator.

This is an API distinction in one process. Fixture references are public, and no security or hidden-data separation is claimed. A later untrusted model/plugin requires a separately qualified execution boundary. The fixture does not derive its reference dimensions by running either estimator.

## Geometry profile

The simplified pinhole relation assumes a fronto-parallel extent at constant camera-axis depth, distortion-corrected pixels, matching focal-length scaling and aligned depth. The seed supplies these numbers as metadata. It does not implement calibration, segmentation, depth registration, distortion removal, arbitrary pose reconstruction or perspective correction.

`fixed-range` uses the shared nominal range and ignores optional depth. `median-depth` validates the complete consumed depth list, sorts at most nine samples and chooses its middle element. Missing or invalid depth causes abstention without fallback. No confidence interval is produced. A median's resistance to one authored outlier does not establish robustness to systematic depth bias or occlusion.

## Evaluation and populations

The observer subtracts each returned height from the separate reference and takes the absolute value. An abstention has no numerical error; it is not assigned zero. Reports retain all eight rows per policy. Coverage and within-tolerance counts use all planned scenes; answered error uses the named per-arm answered population. The common cohort is the intersection of both arms' estimated rows, and both common error sums use those same scene identities.

The joint cohort supports a conditional comparison and may exclude difficult scenes. It therefore always appears beside full coverage and the complete outcome table. An empty joint cohort yields count zero and an unavailable mean, never a numerical win.

## Existing owners

| Concern | Owner |
| --- | --- |
| Capture/calibration manifests, observation-to-state algorithms and comparative uncertainty/error | Perception Lab's bounded experimental adapters |
| Corpus lineage, split exclusion, selection and acquisition/label costs | Data Lab |
| Task/checker contract comparison and independent outcome qualification | Environment Lab and the selected task owner |
| Backend execution, numerical parity and serving measurements | Inference Lab and chosen backend implementation |
| Retaining, correcting and querying observations | Memory Lab over its existing owners |
| Artifact transfer and interconnect observations | Fabric Lab over existing transfer owners |
| Agent learning from observations | RSI Lab |
| Real device control and actuation | Explicit future controller owner; no control authority comes from an estimate |

No production sensing owner has been invented or imported. A future adapter must name actual capture, calibration, model and device revisions, plus unsupported operations. Shared package extraction follows demonstrated reuse.
