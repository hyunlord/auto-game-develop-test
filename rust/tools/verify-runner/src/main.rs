use clap::Parser;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Instant;

// ── CLI ────────────────────────────────────────────────────────────

#[derive(Parser)]
#[command(name = "verify-runner", about = "Run verification specs against Rust tests")]
struct Cli {
    /// Path to the YAML verification spec file
    #[arg(long, short = 's')]
    spec: PathBuf,

    /// Path to write verification_result.json (default: verification_result.json)
    #[arg(long, short = 'o')]
    output: Option<PathBuf>,

    /// Path to write repair_context.json on failure (default: repair_context.json)
    #[arg(long)]
    on_fail: Option<PathBuf>,

    /// Current attempt number (for repair context)
    #[arg(long, default_value = "1")]
    attempt: u32,

    /// Path to previous repair_context.json (for chained retries)
    #[arg(long)]
    previous: Option<PathBuf>,
}

// ── Spec types (parsed from YAML) ──────────────────────────────────

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct VerificationSpec {
    version: String,
    ticket: String,
    description: String,
    checks: Vec<Check>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Check {
    id: String,
    layer: u8,
    description_ko: String,
    description_en: String,
    test_target: Option<String>,
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    scene: Option<String>,
    #[serde(default)]
    assertions: Option<Vec<Assertion>>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct Assertion {
    #[serde(default)]
    node_path: Option<String>,
    #[serde(default)]
    property: Option<String>,
    condition: String,
    #[serde(default)]
    pattern: Option<String>,
    #[serde(default)]
    value: Option<String>,
}

// ── Result types (written to JSON) ─────────────────────────────────

#[derive(Debug, Serialize, Clone)]
struct VerificationResult {
    spec_file: String,
    summary: Summary,
    results: Vec<CheckResult>,
}

#[derive(Debug, Serialize, Clone)]
struct Summary {
    total: usize,
    passed: usize,
    failed: usize,
    skipped: usize,
}

#[derive(Debug, Serialize, Clone)]
struct CheckResult {
    check_id: String,
    layer: u8,
    status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    duration_ms: u64,
}

#[derive(Debug, Serialize)]
struct RepairContext {
    ticket: String,
    attempt: u32,
    failed_checks: Vec<FailedCheck>,
    console_log: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    previous_attempt: Option<String>,
}

#[derive(Debug, Serialize)]
struct FailedCheck {
    id: String,
    layer: u8,
    description_en: String,
    error: String,
    relevant_files: Vec<String>,
    stderr_excerpt: String,
}

// ── Main ───────────────────────────────────────────────────────────

fn main() {
    let cli = Cli::parse();

    // 1. Parse YAML spec
    let spec_content = std::fs::read_to_string(&cli.spec).unwrap_or_else(|e| {
        eprintln!("ERROR: Failed to read spec file '{}': {}", cli.spec.display(), e);
        std::process::exit(2);
    });

    let spec: VerificationSpec = serde_yaml::from_str(&spec_content).unwrap_or_else(|e| {
        eprintln!("ERROR: Failed to parse YAML spec '{}': {}", cli.spec.display(), e);
        std::process::exit(2);
    });

    // 2. Filter to Layer 0 checks only (MVP)
    let layer0_checks: Vec<&Check> = spec.checks.iter().filter(|c| c.layer == 0).collect();
    let skipped_count = spec.checks.len() - layer0_checks.len();

    // 3. Determine the rust workspace root (look for Cargo.toml with [workspace])
    let rust_dir = find_rust_workspace_root(&cli.spec).unwrap_or_else(|| {
        eprintln!("ERROR: Could not find Rust workspace root. Expected 'rust/' directory.");
        std::process::exit(2);
    });

    // 4. Run each Layer 0 check
    let mut results: Vec<CheckResult> = Vec::new();

    for check in &layer0_checks {
        let test_target = check.test_target.as_deref().unwrap_or("");
        if test_target.is_empty() {
            results.push(CheckResult {
                check_id: check.id.clone(),
                layer: 0,
                status: "SKIPPED".into(),
                error: Some("No test_target specified for Layer 0 check".into()),
                duration_ms: 0,
            });
            continue;
        }

        let (package, test_name) = parse_test_target(test_target);

        let start = Instant::now();
        let output = std::process::Command::new("cargo")
            .args([
                "test", "-p", &package, "--", &test_name, "--exact", "--nocapture",
            ])
            .current_dir(&rust_dir)
            .output()
            .unwrap_or_else(|e| {
                eprintln!("ERROR: Failed to execute cargo test: {}", e);
                std::process::exit(2);
            });

        let duration = start.elapsed().as_millis() as u64;
        let passed = output.status.success();

        let error_output = if !passed {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let combined = format!("{}\n{}", stderr, stdout);
            Some(
                combined
                    .lines()
                    .take(30)
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        } else {
            None
        };

        results.push(CheckResult {
            check_id: check.id.clone(),
            layer: 0,
            status: if passed {
                "PASSED".into()
            } else {
                "FAILED".into()
            },
            error: error_output,
            duration_ms: duration,
        });
    }

    // 5. Add skipped checks for Layer 1-2-3
    for check in spec.checks.iter().filter(|c| c.layer > 0) {
        results.push(CheckResult {
            check_id: check.id.clone(),
            layer: check.layer,
            status: "SKIPPED".into(),
            error: None,
            duration_ms: 0,
        });
    }

    // 6. Build summary
    let passed_count = results.iter().filter(|r| r.status == "PASSED").count();
    let failed_count = results.iter().filter(|r| r.status == "FAILED").count();

    let result = VerificationResult {
        spec_file: cli.spec.display().to_string(),
        summary: Summary {
            total: results.len(),
            passed: passed_count,
            failed: failed_count,
            skipped: skipped_count,
        },
        results: results.clone(),
    };

    // 7. Write verification_result.json
    let result_path = cli
        .output
        .unwrap_or_else(|| PathBuf::from("verification_result.json"));
    write_json(&result_path, &result);

    // 8. Handle pass/fail
    if failed_count > 0 {
        let failed_checks: Vec<FailedCheck> = results
            .iter()
            .filter(|r| r.status == "FAILED")
            .map(|r| {
                let check = spec
                    .checks
                    .iter()
                    .find(|c| c.id == r.check_id)
                    .expect("Failed check must exist in spec");
                FailedCheck {
                    id: r.check_id.clone(),
                    layer: r.layer,
                    description_en: check.description_en.clone(),
                    error: r.error.clone().unwrap_or_default(),
                    relevant_files: infer_relevant_files(check),
                    stderr_excerpt: r
                        .error
                        .clone()
                        .unwrap_or_default()
                        .lines()
                        .take(10)
                        .collect::<Vec<_>>()
                        .join("\n"),
                }
            })
            .collect();

        let previous_attempt = cli
            .previous
            .map(|p| std::fs::read_to_string(&p).unwrap_or_default());

        let repair = RepairContext {
            ticket: spec.ticket.clone(),
            attempt: cli.attempt,
            failed_checks,
            console_log: String::new(),
            previous_attempt,
        };

        let fail_path = cli
            .on_fail
            .unwrap_or_else(|| PathBuf::from("repair_context.json"));
        write_json(&fail_path, &repair);

        let layer0_total = layer0_checks.len();
        eprintln!(
            "VERIFICATION FAILED: {}/{} checks passed",
            passed_count, layer0_total
        );
        std::process::exit(1);
    } else {
        let layer0_total = layer0_checks.len();
        eprintln!(
            "VERIFICATION PASSED: {}/{} checks passed ({} skipped)",
            passed_count, layer0_total, skipped_count
        );
        std::process::exit(0);
    }
}

// ── Helpers ────────────────────────────────────────────────────────

fn parse_test_target(target: &str) -> (String, String) {
    let parts: Vec<&str> = target.splitn(2, "::").collect();
    match parts.len() {
        2 => (parts[0].to_string(), parts[1].to_string()),
        1 => (parts[0].to_string(), String::new()),
        _ => ("sim-test".to_string(), String::new()),
    }
}

fn infer_relevant_files(check: &Check) -> Vec<String> {
    if let Some(target) = &check.test_target {
        let parts: Vec<&str> = target.split("::").collect();
        if !parts.is_empty() {
            match parts[0] {
                "sim-test" => return vec!["rust/crates/sim-test/".into()],
                "sim-core" => return vec!["rust/crates/sim-core/src/".into()],
                "sim-systems" => return vec!["rust/crates/sim-systems/src/".into()],
                "sim-engine" => return vec!["rust/crates/sim-engine/src/".into()],
                "sim-bridge" => return vec!["rust/crates/sim-bridge/src/".into()],
                _ => {}
            }
        }
    }
    vec![]
}

fn find_rust_workspace_root(spec_path: &std::path::Path) -> Option<PathBuf> {
    // Walk up from the spec file looking for a rust/ directory with Cargo.toml
    let mut current = spec_path
        .canonicalize()
        .ok()?
        .parent()?
        .to_path_buf();

    loop {
        let candidate = current.join("rust").join("Cargo.toml");
        if candidate.exists() {
            return Some(current.join("rust"));
        }
        // Also check if we ARE in the rust directory
        let cargo = current.join("Cargo.toml");
        if cargo.exists() {
            if let Ok(content) = std::fs::read_to_string(&cargo) {
                if content.contains("[workspace]") {
                    return Some(current);
                }
            }
        }
        if !current.pop() {
            break;
        }
    }
    None
}

fn write_json<T: Serialize>(path: &std::path::Path, data: &T) {
    let json = serde_json::to_string_pretty(data).unwrap_or_else(|e| {
        eprintln!("ERROR: Failed to serialize JSON: {}", e);
        std::process::exit(2);
    });
    std::fs::write(path, json).unwrap_or_else(|e| {
        eprintln!("ERROR: Failed to write '{}': {}", path.display(), e);
        std::process::exit(2);
    });
}
