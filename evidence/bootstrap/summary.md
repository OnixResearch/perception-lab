# Perception Lab authored height comparison

Eight public synthetic observation records; no camera, image processing, model or hidden evaluation. Pixel heights, depths and reference heights are authored.

| Policy | Estimated/planned | Abstained | Within 10 mm/planned | Answered absolute error sum/count (mm) | Common-cohort error sum/count (mm) |
| --- | --- | --- | --- | --- | --- |
| fixed-range | 7/8 | 1 | 3/8 | 440/7 | 440/5 |
| median-depth | 5/8 | 3 | 4/8 | 81/5 | 81/5 |

Common cohort (5 scenes): near-clean, far-clean, nominal-clean, depth-outlier, occluded-height. Both error numerators in that column use these exact identities. Answered-only errors use different populations and cannot alone establish a better estimator. Missing estimates have no numerical error, never zero error. The declared tolerance is 10 mm.

## Every outcome

| Policy | Scene | Outcome | Height (mm) | Reference (mm) | Absolute error (mm) |
| --- | --- | --- | --- | --- | --- |
| fixed-range | near-clean | estimated | 400 | 200 | 200 |
| fixed-range | far-clean | estimated | 200 | 300 | 100 |
| fixed-range | nominal-clean | estimated | 200 | 200 | 0 |
| fixed-range | depth-outlier | estimated | 240 | 300 | 60 |
| fixed-range | missing-depth | estimated | 300 | 300 | 0 |
| fixed-range | invalid-depth | estimated | 300 | 300 | 0 |
| fixed-range | occluded-height | estimated | 120 | 200 | 80 |
| fixed-range | invalid-focal | invalid-geometry | null | 200 | null |
| median-depth | near-clean | estimated | 200 | 200 | 0 |
| median-depth | far-clean | estimated | 300 | 300 | 0 |
| median-depth | nominal-clean | estimated | 200 | 200 | 0 |
| median-depth | depth-outlier | estimated | 301 | 300 | 1 |
| median-depth | missing-depth | missing-depth | null | 300 | null |
| median-depth | invalid-depth | invalid-depth | null | 300 | null |
| median-depth | occluded-height | estimated | 120 | 200 | 80 |
| median-depth | invalid-focal | invalid-geometry | null | 200 | null |

## Interpretation

Both arms use height = pixel height × range / vertical focal length, rounded to integer millimeters with ties upward. Fixed-range uses the shared 2000 mm assumption; median-depth uses a valid odd set of 1–9 samples or abstains. It rejects invalid depth values rather than dropping them or falling back. The estimator API never receives reference heights or scene condition labels. References remain public in this same-process development fixture; this is no isolation or hidden-test guarantee.

The occluded silhouette is underestimated by both arms. A valid depth cannot restore an unobserved object extent. The fixture illustrates a mechanism under chosen inputs; it does not establish real sensor accuracy, image-model performance, plant measurement validity, robustness rates or generalization. Confidence and uncertainty calibration are absent, and physical latency/cost is unmeasured. No acquisition, calibration, segmentation, lens correction or real dataset processing ran.

All planned scenes remain in each arm. `inputs.json` records observations, references and bounds; `results.json` records all outcomes and population counts. Source revision is unrecorded in these generic run files; retained bootstrap manifests bind exact source separately. The empty `COMPLETE` marker means artifact publication completed, not that every scene was estimated or within tolerance.
