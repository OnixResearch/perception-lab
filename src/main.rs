//! CLI, serialization and fresh-directory publication shell.

use std::env;
use std::fmt::Write as FmtWrite;
use std::fs::{self, OpenOptions};
use std::io::Write as IoWrite;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use perception_lab::{compare, fixture, Comparison, Suite};

const HELP: &str = "Perception Lab: authored pinhole-height comparison\n\nUsage:\n  perception-lab benchmark --out NEW_DIRECTORY\n  perception-lab --help\n\nThe output directory must be new; its parent must exist.\nWrites inputs.json, results.json, summary.md, then an empty COMPLETE marker.\nRuns synthetic observation metadata, not cameras or image models.\n";

enum Command {
    Help,
    Benchmark(PathBuf),
}

fn parse(args: &[String]) -> Result<Command, String> {
    match args {
        [arg] if arg == "--help" || arg == "-h" => Ok(Command::Help),
        [command, flag, path]
            if command == "benchmark"
                && flag == "--out"
                && !path.is_empty()
                && !path.starts_with('-') =>
        {
            Ok(Command::Benchmark(PathBuf::from(path)))
        }
        _ => Err("expected `benchmark --out NEW_DIRECTORY` or `--help`".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let command = match parse(&args) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{error}\n\n{HELP}");
            return ExitCode::from(2);
        }
    };
    match command {
        Command::Help => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        Command::Benchmark(path) => match benchmark(&path) {
            Ok(summary) => {
                print!("{summary}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("perception-lab: {error}");
                ExitCode::FAILURE
            }
        },
    }
}

fn benchmark(path: &Path) -> Result<String, String> {
    let suite = fixture::pinhole_heights();
    let results = compare(&suite)?;
    let inputs = input_json(&suite);
    let report = report_json(&suite, &results);
    let summary = summary_markdown(&suite, &results);
    fs::create_dir(path).map_err(|error| {
        format!(
            "cannot create new output directory {}: {error}",
            path.display()
        )
    })?;
    for (name, content) in [
        ("inputs.json", inputs.as_str()),
        ("results.json", report.as_str()),
        ("summary.md", summary.as_str()),
    ] {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.join(name))
            .map_err(|error| format!("incomplete output at {}: {error}", path.display()))?;
        file.write_all(content.as_bytes())
            .map_err(|error| format!("incomplete output at {}: {error}", path.display()))?;
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.join("COMPLETE"))
        .map_err(|error| format!("incomplete output at {}: {error}", path.display()))?;
    Ok(summary)
}

fn quoted(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch if ch <= '\u{1f}' => write!(out, "\\u{:04x}", ch as u32).expect("String write"),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn optional<T: ToString>(value: Option<T>) -> String {
    value.map_or_else(|| "null".into(), |value| value.to_string())
}

fn input_json(suite: &Suite) -> String {
    let scenes: Vec<_> = suite.scenes.iter().map(|scene| {
        let depth = scene.observation.depth_samples_mm.as_ref().map_or_else(|| "null".into(), |samples| format!("[{}]", samples.iter().map(ToString::to_string).collect::<Vec<_>>().join(",")));
        format!("{{\"id\":{},\"condition\":{},\"observation\":{{\"pixel_height_px\":{},\"focal_y_px\":{},\"depth_samples_mm\":{}}},\"evaluator_reference_height_mm\":{}}}",
            quoted(&scene.id),quoted(&scene.condition),scene.observation.pixel_height_px,scene.observation.focal_y_px,depth,scene.reference_height_mm)
    }).collect();
    format!("{{\"schema\":\"perception-lab.inputs.v1\",\"suite_id\":{},\"visibility\":\"public-authored-development-fixture-no-heldout-split\",\"observation_source\":\"authored-metadata-no-images-or-sensors\",\"reference_role\":\"evaluator-only-api-input-public-in-this-fixture\",\"nominal_range_mm\":{},\"tolerance_mm\":{},\"rounding\":\"nearest-integer-mm-ties-up\",\"bounds\":{{\"max_scenes\":64,\"pixel_and_focal_min\":1,\"pixel_and_focal_max\":10000,\"range_min_mm\":1,\"range_max_mm\":10000,\"depth_sample_min\":1,\"depth_sample_max\":9,\"depth_sample_count_must_be_odd\":true,\"reference_height_max_mm\":100000000}},\"scenes\":[{}]}}\n",quoted(&suite.id),suite.nominal_range_mm,suite.tolerance_mm,scenes.join(",\n"))
}

fn report_json(suite: &Suite, result: &Comparison) -> String {
    let common = result
        .common_scene_ids
        .iter()
        .map(|id| quoted(id))
        .collect::<Vec<_>>()
        .join(",");
    let arms: Vec<_> = result.arms.iter().map(|arm| {
        let rows: Vec<_> = arm.rows.iter().map(|row| {
            let estimated = row.outcome.estimate();
            format!("{{\"scene_id\":{},\"outcome\":{},\"estimated_height_mm\":{},\"used_range_mm\":{},\"reference_height_mm\":{},\"absolute_error_mm\":{},\"within_tolerance\":{},\"confidence\":null}}",quoted(&row.scene_id),quoted(row.outcome.name()),optional(estimated.map(|e|e.height_mm)),optional(estimated.map(|e|e.used_range_mm)),row.reference_height_mm,optional(row.absolute_error_mm),row.within_tolerance)
        }).collect();
        format!("{{\"policy\":{},\"planned\":{},\"estimated\":{},\"abstained\":{},\"within_tolerance\":{{\"count\":{},\"denominator\":{}}},\"answered_error\":{{\"absolute_error_sum_mm\":{},\"count\":{}}},\"common_error\":{{\"absolute_error_sum_mm\":{},\"count\":{}}},\"rows\":[{}]}}",quoted(arm.policy.name()),arm.planned,arm.estimated,arm.abstained,arm.within_tolerance,arm.planned,arm.absolute_error_sum_mm,arm.estimated,arm.common_absolute_error_sum_mm,result.common_scene_ids.len(),rows.join(",\n"))
    }).collect();
    format!("{{\"schema\":\"perception-lab.report.v1\",\"suite_id\":{},\"package_version\":{},\"source_revision\":null,\"source_revision_status\":\"not_recorded\",\"measurement_scope\":\"authored geometry and missingness mechanics only\",\"confidence_status\":\"not-estimated-or-calibrated\",\"physical_latency_ms\":null,\"common_scene_ids\":[{}],\"arms\":[{}]}}\n",quoted(&suite.id),quoted(env!("CARGO_PKG_VERSION")),common,arms.join(",\n"))
}

fn ratio(sum: u64, count: usize) -> String {
    if count == 0 {
        "n/a (no estimates)".into()
    } else {
        format!("{sum}/{count}")
    }
}

fn summary_markdown(suite: &Suite, result: &Comparison) -> String {
    let mut text=String::from("# Perception Lab authored height comparison\n\nEight public synthetic observation records; no camera, image processing, model or hidden evaluation. Pixel heights, depths and reference heights are authored.\n\n| Policy | Estimated/planned | Abstained | Within 10 mm/planned | Answered absolute error sum/count (mm) | Common-cohort error sum/count (mm) |\n| --- | --- | --- | --- | --- | --- |\n");
    for arm in &result.arms {
        writeln!(
            text,
            "| {} | {}/{} | {} | {}/{} | {} | {} |",
            arm.policy.name(),
            arm.estimated,
            arm.planned,
            arm.abstained,
            arm.within_tolerance,
            arm.planned,
            ratio(arm.absolute_error_sum_mm, arm.estimated),
            ratio(
                arm.common_absolute_error_sum_mm,
                result.common_scene_ids.len()
            )
        )
        .expect("String write");
    }
    writeln!(text,"\nCommon cohort ({} scenes): {}. Both error numerators in that column use these exact identities. Answered-only errors use different populations and cannot alone establish a better estimator. Missing estimates have no numerical error, never zero error. The declared tolerance is {} mm.\n",result.common_scene_ids.len(),result.common_scene_ids.join(", "),suite.tolerance_mm).expect("String write");
    text.push_str("## Every outcome\n\n| Policy | Scene | Outcome | Height (mm) | Reference (mm) | Absolute error (mm) |\n| --- | --- | --- | --- | --- | --- |\n");
    for arm in &result.arms {
        for row in &arm.rows {
            writeln!(
                text,
                "| {} | {} | {} | {} | {} | {} |",
                arm.policy.name(),
                row.scene_id,
                row.outcome.name(),
                optional(row.outcome.estimate().map(|e| e.height_mm)),
                row.reference_height_mm,
                optional(row.absolute_error_mm)
            )
            .expect("String write");
        }
    }
    text.push_str("\n## Interpretation\n\nBoth arms use height = pixel height × range / vertical focal length, rounded to integer millimeters with ties upward. Fixed-range uses the shared 2000 mm assumption; median-depth uses a valid odd set of 1–9 samples or abstains. It rejects invalid depth values rather than dropping them or falling back. The estimator API never receives reference heights or scene condition labels. References remain public in this same-process development fixture; this is no isolation or hidden-test guarantee.\n\nThe occluded silhouette is underestimated by both arms. A valid depth cannot restore an unobserved object extent. The fixture illustrates a mechanism under chosen inputs; it does not establish real sensor accuracy, image-model performance, plant measurement validity, robustness rates or generalization. Confidence and uncertainty calibration are absent, and physical latency/cost is unmeasured. No acquisition, calibration, segmentation, lens correction or real dataset processing ran.\n\nAll planned scenes remain in each arm. `inputs.json` records observations, references and bounds; `results.json` records all outcomes and population counts. Source revision is unrecorded in these generic run files; retained bootstrap manifests bind exact source separately. The empty `COMPLETE` marker means artifact publication completed, not that every scene was estimated or within tolerance.\n");
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escaping_and_missing_measurement_rendering() {
        assert_eq!(quoted("\"\\\n\u{0000}é"), "\"\\\"\\\\\\n\\u0000é\"");
        assert_eq!(optional::<u64>(None), "null");
        assert_eq!(ratio(0, 0), "n/a (no estimates)");
    }
}
