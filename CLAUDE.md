# Auto Game Development — CLAUDE.md

## Project Overview

ECS-based simulation game using Rust (hecs) for simulation logic and Godot 4 for rendering/UI.
All simulation logic is in Rust; GDScript is UI-only.

## Workspace Structure

```
rust/
├── crates/
│   ├── sim-core/       # Core components, events, resources
│   ├── sim-systems/    # System functions (population, aging, stress, etc.)
│   ├── sim-engine/     # SimEngine orchestrator
│   ├── sim-bridge/     # FFI bridge to Godot (Phase 2)
│   ├── sim-data/       # Data definitions, scenario configs
│   └── sim-test/       # Test harness + integration tests
└── tools/
    └── verify-runner/  # Verification spec runner CLI
```

## Build & Test

```bash
cd rust && cargo build --workspace
cd rust && cargo test --workspace
cd rust && cargo clippy --workspace -- -D warnings
```

## Verification Protocol

After implementing any feature that has an associated verification_spec.yaml:

1. Run the standard gate:
   ```
   cd rust && cargo test --workspace && cargo clippy --workspace -- -D warnings
   ```

2. Run the verification runner:
   ```
   cd rust && cargo run -p verify-runner -- --spec ../specs/<spec_file>.yaml
   ```

3. Interpret exit codes:
   - Exit 0 → ALL PASS. Commit with message: "feat(TICKET): [description] ✅ verified"
   - Exit 1 → FAIL. Read repair_context.json, fix the failing check, re-run step 2.
     - Maximum 3 attempts.
     - If the same error appears in 2 consecutive attempts → STOP. This is a design problem, not a code bug.
   - Exit 2 → INFRASTRUCTURE ERROR. Report to developer.

4. NEVER modify files under tests/ or specs/ to make tests pass.
5. NEVER modify verify-runner source code.
6. NEVER delete or rename snapshot files (*.snap) to avoid test failures.
