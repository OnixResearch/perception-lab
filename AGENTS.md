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

## Cross-Repo Rising-Tide Mandate

- **Never work around upstream bugs locally — fix them upstream:** Whenever an experiment, workflow, or integration uncovers a bug, missing primitive, performance bottleneck, or ergonomic gap in any of our repositories (`OnixResearch/*`, `onixcomputer/*`, `brittonr/*` — including `lattice`, `kiln`, `mneme`, `cairn`, `vein`, `octet`, `noble-lang`, `onix-core`, `OnixOS`, `rsi-lab`, and all `*-lab` repos), spawn a dedicated swarm worker (with a narrow Kiln claim) to fix it upstream in that repository with regression tests and merge to `main`, then immediately update the consuming repository and verify end-to-end.
- **No silent local workarounds:** Do not leave permanent monkey-patches or copy-pasted fallbacks in one repo for defects that belong in another owned repo; every improvement compounds across the entire ecosystem (*rising tides raise all ships*).

## Lattice-First Orchestration Mandate

- **Orchestrate multi-step & multi-lab workflows in Lattice (`*.ncl`), not Python or Bash glue:** Whenever a workflow chains two or more stages, invokes multiple `OnixResearch/*-lab` or fleet binaries, fans out parallel checks/arms, or branches on pass/fail/promotion gates, author and run it as a typed **Lattice Nickel DAG (`*.ncl`)** via `lattice` (calling compiled Rust CLIs directly from Lattice nodes, using native `Condition`, `Merge(All)`, and `Merge(First)` edges) rather than writing sequential Python or Bash orchestrator scripts.
- **Keep leaf helpers thin and atomic:** Python or shell scripts are strictly for single-node atomic compute/adapters (e.g., thin JSON formatting, GPU worker kernels, or single-stage unit logic), never for multi-stage pipeline orchestration, ad-hoc retry loops, or stringing together multiple lab tools.
- **Fix Lattice upstream when orchestration hits a gap:** If a workflow cannot be expressed cleanly in Lattice (e.g., missing node policy, timeout/resume behavior, or conditional merge edge case), apply the **Cross-Repo Rising-Tide Mandate** — fix it upstream in `OnixResearch/lattice` with regression tests and merge to `main` instead of falling back to Python/Bash orchestration.
