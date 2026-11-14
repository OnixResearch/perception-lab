# Source review

Inspected 2026-11-14. This is a scoped design/source review, not execution of upstream products. No upstream product implementation is copied into the seed. The pinned Rust/Nix/CI scaffold is adapted from the already qualified Environment Lab seed.

## Geometry reference

[OpenCV 4.12.0 Camera Calibration and 3D Reconstruction](https://docs.opencv.org/4.12.0/d9/d0c/group__calib3d.html) documents the distortion-free pinhole projection and pixel-unit focal lengths. For two fronto-parallel points at one camera-axis depth, subtracting their vertical projections gives the restricted relation used here: height equals pixel extent times depth divided by vertical focal length. That derivation is our bounded fixture model. OpenCV is not linked or executed, and its general camera-calibration functionality is not implemented by this seed.

## Existing lab interfaces inspected

| Source | Pinned revision / inspected file | Relevant boundary |
| --- | --- | --- |
| Data Lab | [`b669405fa4bb0582963de8e1340c53bf5f67707d`, `src/lib.rs`](https://github.com/OnixResearch/data-lab/blob/b669405fa4bb0582963de8e1340c53bf5f67707d/src/lib.rs) | Explicit corpus records, split and lineage/cost populations are a future corpus contract; they do not perform sensor calibration. |
| Environment Lab | [`e070cf3683c8e09a33207f4100df963df5d0eef3`, `src/lib.rs`](https://github.com/OnixResearch/environment-lab/blob/e070cf3683c8e09a33207f4100df963df5d0eef3/src/lib.rs) | Producer candidates and separate assessments distinguish returned output from accepted task outcome. |
| Memory Lab | [`419922d2dfefd6ad7712ed9d9e81d8639cab7107`, `src/lib.rs`](https://github.com/OnixResearch/memory-lab/blob/419922d2dfefd6ad7712ed9d9e81d8639cab7107/src/lib.rs) | Adapter inputs exclude expected answers; corrections and unknown values remain explicit. Perception follows this input/reference separation without wrapping a memory backend. |
| Fabric Lab | [`cb8d626f47b10102985e340ec9832770fee6cdcb`, `docs/architecture.md`](https://github.com/OnixResearch/fabric-lab/blob/cb8d626f47b10102985e340ec9832770fee6cdcb/docs/architecture.md) | Transfer behavior and physical interconnect evidence remain distinct from semantic perception results. |

Read the [lab map](https://github.com/OnixResearch/environment-lab/blob/e070cf3683c8e09a33207f4100df963df5d0eef3/docs/lab-map.md) for the pre-existing research boundaries. The inspection above does not imply any adapter was integrated, those projects' tests were rerun, or their results qualify this experiment.

## Follow-up evidence needed

Real image decoding, segmentation, calibration and depth registration require selected implementations with pinned code and licenses. Actual cameras and reference instruments require identified hardware, configuration and calibration records. No present camera accuracy, modality advantage, plant-growth validity or diagnostic capability is inferred from repository names or the synthetic fixture.
