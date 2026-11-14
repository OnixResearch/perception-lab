# Bootstrap validation evidence

This directory retains the first locally executed authored seed comparison and its validation logs. The fixture scope is: Public authored bounded pinhole-height observations and evaluator references; fixed nominal range versus median depth, coverage and common-cohort errors. No images, cameras, learned models, measured physical sensor accuracy or uncertainty calibration.

## Observed local validation

- Formatting and Clippy with warnings denied passed.
- All-target tests passed: **10 tests**. The separate documentation-test command also passed.
- Two independent CLI invocations produced byte-identical `inputs.json`, `results.json`, `summary.md`, and empty `COMPLETE` files.
- Exact code and build-input SHA-256 identities were stable throughout validation.

Read [summary.md](summary.md) for the complete outcome population, [results.json](results.json) for every row, and [manifest.json](manifest.json) for commands, toolchain versions, identities and log hashes. `COMPLETE` records successful publication of the experiment artifacts, not success of every planned scene.

The generic run format leaves the source commit unrecorded because the bootstrap executes before publication. The manifest binds exact implementation/build bytes. Documentation and this evidence index may subsequently change without changing that tested source identity.

## CI qualification

Local Nix was unavailable. GitHub Actions is configured to run the pinned Nix checks, package build and seed comparison on `ubuntu-24.04`; its observed result will be recorded separately after execution. Configured aarch64/Linux and Darwin outputs are not claimed as tested platforms.
