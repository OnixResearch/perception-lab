# Perception Lab

Reproducible comparisons of how observations become estimates of physical state: sensor calibration, geometry, multimodal fusion, uncertainty, missingness and robustness against declared references.

The initial executable is a dependency-free Rust comparison over **eight authored pinhole-height scenes**. It consumes synthetic pixel-height and depth metadata. No camera, image model, captured dataset, physical calibration or hydroponics experiment has been run.

## Run the seed

```sh
nix develop
cargo test --locked
mkdir -p runs
cargo run --locked -- benchmark --out runs/first-baseline
```

The output directory must be new and its parent must exist. The CLI writes `inputs.json`, `results.json`, `summary.md`, then an empty `COMPLETE` marker. The marker means publication finished; it does not mean all scenes produced accurate estimates. Cargo commands also work with the pinned Rust 1.85.1 toolchain outside Nix.

## Implemented comparison

| Area | Seed scope |
| --- | --- |
| Observations | Authored silhouette height in pixels, vertical focal length in pixels, optional depth samples in millimeters |
| Estimators | `fixed-range` uses a shared 2000 mm assumption; `median-depth` uses a bounded valid odd sample set or abstains |
| Projection | Pixel height × range / focal length, rounded to integer millimeters with ties upward |
| Conditions | Different ranges, one admitted depth outlier, missing/invalid depth, partial silhouette and invalid calibration |
| References | Independently authored heights passed only to the evaluator; public development values |
| Reporting | Every scene-policy outcome, coverage, within-tolerance counts and both arms' errors on a common answered cohort |
| Unmeasured | Camera/model accuracy, calibrated uncertainty, acquisition/processing cost and physical repeatability |

The fixed-range arm estimates seven of eight scenes; median-depth estimates five. On the same five jointly answered scenes, absolute-error sums are 440 mm and 81 mm, respectively. Their mean errors on that common cohort are 88 mm and 16.2 mm. Within the authored 10 mm tolerance, the complete-population counts are 3/8 and 4/8. The partial-silhouette scene is wrong by 80 mm in both arms: correct range cannot recover an unobserved extent.

These are fixture mechanics under chosen public inputs. They do not demonstrate a superior real perception system. In particular, answered-only error uses different scene populations and must be read alongside coverage and the common cohort.

## Research direction

1. Capture aligned RGB/depth observations with independent dimension measurements, calibration evidence and session-separated splits.
2. Compare geometry, RGB and RGB-plus-depth estimators under shared observations and budgets.
3. Measure accuracy, calibrated uncertainty and abstention under lighting, occlusion, drift and missingness.
4. Validate plant geometry and growth estimates against longitudinal reference measurements.
5. Add spectral, RF or chemical sensing only with aligned references and a named incremental-value question.

Perception Lab owns observation-to-state comparisons. Data Lab retains corpus lineage and selection; Environment Lab retains reusable task/checker comparisons; Inference Lab retains model execution; Memory Lab retains retention/correction. Control and physical actuation need a separately owned program.

## Read next

- [Architecture and ownership](docs/architecture.md)
- [Experiment protocol](docs/experiment-protocol.md)
- [Pinned source review](docs/source-review.md)
- [Research roadmap](docs/roadmap.md)
- [Contribution instructions](AGENTS.md)
- [Seed OpenSpec change](openspec/changes/seed-pinhole-height/proposal.md)

Bootstrap validation logs and source-bound run evidence are retained under `evidence/bootstrap` after verification. Configured Nix outputs include Linux and Darwin; configuration alone does not establish execution on every platform.

## Validation and evidence

All **10 tests** passed, along with formatting and Clippy with warnings denied. Two locally executed seed runs produced byte-identical artifacts with stable implementation/build-input hashes. [Pinned Nix CI](https://github.com/OnixResearch/perception-lab/actions/runs/43626592362) also passed its checks, build and seed execution on the configured Linux runner. Read the [retained evidence](evidence/bootstrap/README.md) for exact scope, source identities and outcomes.

The [lab map](docs/lab-map.md) connects this charter to the other nine labs. The [roadmap](docs/roadmap.md) links the five filed follow-ups and their sequence.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
