# Height-comparison requirements

## Estimation

- SHALL estimate from observation/calibration without accepting reference height or condition labels.
- SHALL implement finite pinhole projection with explicit half-up integer rounding.
- SHALL return typed abstention for invalid geometry or unavailable/invalid consumed depth.
- SHALL retain admitted occluded/noisy observations as potentially inaccurate estimates; no evaluator labels may be used to repair them.

## Evaluation

- SHALL preserve all planned scene-policy rows and their exact outcome.
- SHALL report estimated/abstained counts, total error numerator and its denominator, and within-tolerance count over all planned scenes.
- SHALL report both arms on one named common answered cohort.
- SHALL leave confidence/physical costs unknown and distinguish authored fixture results from sensor/model qualification.

## Publication

- SHALL create a fresh output directory and refuse to overwrite an existing directory.
- SHALL publish `inputs.json`, `results.json`, `summary.md`, then an empty `COMPLETE` marker.
- SHALL retain inputs, bounds, metric populations and limitations in the artifacts.
- SHALL give deterministic outputs for this deterministic fixture, without inferring physical repeatability from that property.
