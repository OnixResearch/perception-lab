# Research roadmap

## Seed

Make projected-height geometry, range assumptions, missing depth, partial silhouettes and complete-population reporting inspectable. This stage uses authored metadata and references only.

## Follow-up sequence

| Planned issue | Scope and prerequisites |
| --- | --- |
| Calibrated paired capture cohort | Capture known objects with aligned RGB/depth, independently measured dimensions, calibration evidence and object/session splits. Foundation for real comparisons. |
| Real geometry/RGB/RGB-depth baselines | Consume the fixed cohort, implement actual preprocessing and estimator adapters, preserve full coverage and matched cohorts. Depends on qualified capture. |
| Uncertainty and acquisition-shift qualification | Evaluate lighting, occlusion, calibration drift and missingness with frozen decisions and real repeat sessions. Depends on capture and real estimators. |
| Plant geometry and longitudinal growth | Independently reference canopy dimensions over time, retain tracking/calibration failures, distinguish geometry from nutrient/disease claims. Depends on qualified geometry and uncertainty. |
| Additional sensor modality comparison | Select one named spectral, RF or chemical-sensing question with synchronized reference measurements and measured acquisition cost. Requires aligned data and a conventional baseline. |

Data Lab supplies corpus lineage/selection and split/cost analysis; Environment Lab supplies relevant task/checker experiment contracts. Inference Lab supplies the selected model-execution measurements. Memory Lab can compare retention and correction of observed histories after useful state estimates exist. Physical actuation is outside this research charter.

Do not infer plant diagnosis from growth estimates, depth quality from synthetic corruptions, or a modality advantage from unmatched acquisitions. Negative results and unsupported operations remain useful deliverables.
