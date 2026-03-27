# Verification Spec Schema (v1.0)

## Overview

Verification specs are YAML files that define checks to verify simulation behavior.
Each check targets a specific layer of the architecture:

| Layer | Name | Method | Phase |
|-------|------|--------|-------|
| 0 | Rust Headless | `cargo test` | Phase 1 (current) |
| 1 | FFI Bridge | SimBridge method call | Phase 2 |
| 2 | Godot UI | GdUnit4 scene test | Phase 2 |
| 3 | Visual | Screenshot comparison | Phase 3 |

## Top-Level Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `version` | string | yes | Schema version, currently `"1.0"` |
| `ticket` | string | yes | Ticket ID (e.g., `"WS-042"`) |
| `description` | string | yes | Human-readable description (Korean) |
| `checks` | list | yes | List of Check objects |

## Check Object

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `id` | string | yes | Unique check ID (e.g., `"CHK-001"`) |
| `layer` | integer | yes | Architecture layer: 0, 1, 2, or 3 |
| `description_ko` | string | yes | Korean description |
| `description_en` | string | yes | English description |
| `test_target` | string | Layer 0 | Format: `"crate-name::test_function_name"` |
| `method` | string | Layer 1 | SimBridge method to call |
| `scene` | string | Layer 2 | Godot scene path |
| `assertions` | list | Layer 1-2 | List of Assertion objects |

## Assertion Object

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `node_path` | string | Layer 2 | Godot node path pattern |
| `property` | string | Layer 1-2 | Property to inspect |
| `condition` | string | yes | Condition type: `"has_key"`, `"matches"`, `"> 0"`, `"not_empty"` |
| `pattern` | string | no | Regex pattern for `"matches"` condition |
| `value` | string | no | Expected value for `"has_key"` or equality checks |

## Layer 0 Example

```yaml
version: "1.0"
ticket: "WS-042"
description: "정착지 인구 표시 검증"

checks:
  - id: "CHK-001"
    layer: 0
    description_ko: "정착지 인구가 0이 아닌 실제 숫자"
    description_en: "Settlement population nonzero after founding"
    test_target: "sim-test::settlement_population_nonzero"
```

## verify-runner Behavior

- **Layer 0**: Parses `test_target` as `"crate::test_name"`, runs `cargo test -p <crate> -- <test_name> --exact --nocapture`
- **Layer 1-3**: Skipped in Phase 1 (status: `"SKIPPED"`)
- **Output**: `verification_result.json` (always), `repair_context.json` (on failure)
- **Exit codes**: 0 = all pass, 1 = failures, 2 = infrastructure error
