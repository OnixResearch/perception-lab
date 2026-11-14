# Working in Perception Lab

Compare observation-to-physical-state estimators under declared references, missingness and acquisition conditions. Read the architecture, experiment protocol and source review before changing the experiment.

- Keep estimation, validation and metric aggregation in a pure Rust core. Keep files, cameras, processes, clocks, network and serialization in explicit shells/adapters.
- Estimators receive observations and permitted calibration only. Reference measurements, scenario labels and future observations belong to the evaluator. A type boundary in one process is not isolation from a malicious implementation.
- Preserve every planned scene, invalid observation, abstention and failure. Report coverage and a shared answered cohort alongside answered-only errors. An estimator cannot improve its reported quality merely by hiding hard scenes.
- Bind units, geometry assumptions, calibration, rounding, numeric bounds, sensor revisions and processing steps. Distinguish authored values, simulated corruption and real measured observations.
- No confidence, uncertainty calibration, generalization, disease diagnosis or physical accuracy claim follows from a synthetic geometry fixture. Unknown measurements stay unknown.
- Split real captures by object and acquisition session before deriving crops/frames. Frozen reference measurements cannot be tuned to the estimator under evaluation.
- Data Lab retains corpus lineage/selection; Environment Lab retains reusable task/checker experiments; Inference Lab retains backend execution; Memory Lab retains observation retention/correction. Physical actuation belongs to an explicitly chosen controller owner.
- Update the OpenSpec proposal/design/spec/tasks before semantic changes. Complete checkboxes only from observed evidence.
- Run formatting, Clippy with warnings denied, meaningful tests and the bounded experiment. Run pinned Nix checks when available and record platform scope. Avoid tests that merely restate implementation.
- Publish to a fresh directory, with an empty `COMPLETE` marker last. That marker means file publication finished, not that every estimate succeeded. Keep ordinary runs ignored and compact reviewed evidence source-bound.

Never copy a production driver/model into an experimental adapter and attribute its missing behavior to the upstream product. Extract shared components only after demonstrated use by several actual consumers.
