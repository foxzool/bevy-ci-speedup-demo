# Bevy CI Speedup Demo (`bevy 0.20`)

Minimal reproducible companion repository demonstrating the practical Rust / Bevy CI/CD patterns covered in the article:

1. **`[profile.ci-test]` at `opt-level = 1`** while dependencies remain at `opt-level = 3` (via `[profile.dev.package."*"]`) and local runs can stay at `opt-level = 0`.
2. **Lock-free lane ordering** (`guard` → standalone `clippy` → concurrent `fmt` + `nextest`) to avoid `Blocking waiting for file lock on build directory`.
3. **Isolated JUnit XML + Top-15 slowest test summary** using `cargo-nextest` `--tool-config-file` (works on `nextest 0.9.96` without `--junit-path`).
4. **GitHub Actions template** with docs-only Compare API routing, PR concurrency cancellation, and non-fatal `continue-on-error: true` on summary artifact uploads.

## Quick A/B Benchmark (`opt-level = 0` vs `opt-level = 1`)

Requires Rust + [`cargo-nextest`](https://nexte.st/):

```bash
# Baseline: workspace crate at opt-level = 0 (dependencies still opt-level = 3)
CARGO_PROFILE_CI_TEST_OPT_LEVEL=0 cargo nextest run --cargo-profile ci-test --no-run
CARGO_PROFILE_CI_TEST_OPT_LEVEL=0 cargo nextest run --cargo-profile ci-test

# Optimized: workspace crate at opt-level = 1
CARGO_PROFILE_CI_TEST_OPT_LEVEL=1 cargo nextest run --cargo-profile ci-test --no-run
CARGO_PROFILE_CI_TEST_OPT_LEVEL=1 cargo nextest run --cargo-profile ci-test
```

## Full Lane Pipeline + Slowest Tests Summary

```bash
bash scripts/ci_lanes.sh
```
