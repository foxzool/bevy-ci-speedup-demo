#!/usr/bin/env bash
# Demonstrate lock-free Bevy CI lane ordering:
#   1. guard (exclusive CPU guardrail)
#   2. clippy (standalone lane before concurrent lanes -> zero Cargo build-dir lock contention)
#   3. concurrent lanes: fmt + rest nextest (with isolated JUnit via --tool-config-file)
set -euo pipefail

OPT_LEVEL="${CARGO_PROFILE_CI_TEST_OPT_LEVEL:-${CARGO_PROFILE_DEV_OPT_LEVEL:-1}}"
NEXTEST_PROFILE="${NEXTEST_PROFILE:-ci}"
JUNIT_DIR="${CI_JUNIT_DIR:-$(mktemp -d "${TMPDIR:-/tmp}/bevy-ci-junit.XXXXXX")}"
CLEANUP_JUNIT=0
if [[ -z "${CI_JUNIT_DIR:-}" ]]; then
  CLEANUP_JUNIT=1
fi
cleanup() {
  if [[ "$CLEANUP_JUNIT" == "1" ]]; then
    rm -rf "$JUNIT_DIR"
  fi
}
trap cleanup EXIT

write_junit_cfg() {
  local cfg_path="$1"
  local xml_path="$2"
  cat >"$cfg_path" <<EOF
[profile.${NEXTEST_PROFILE}.junit]
path = "${xml_path}"
EOF
}

write_junit_cfg "${JUNIT_DIR}/guard.toml" "${JUNIT_DIR}/guard.xml"
write_junit_cfg "${JUNIT_DIR}/rest.toml" "${JUNIT_DIR}/rest.xml"

echo "[1/3] guard lane (CARGO_PROFILE_CI_TEST_OPT_LEVEL=${OPT_LEVEL})"
CARGO_PROFILE_CI_TEST_OPT_LEVEL="${OPT_LEVEL}" \
  cargo nextest run --locked --profile "${NEXTEST_PROFILE}" --cargo-profile ci-test \
  --tool-config-file "demo:${JUNIT_DIR}/guard.toml" \
  -E 'test(/cpu_guardrail_/)'

echo "[2/3] standalone clippy lane (avoids dev build-dir lock contention)"
cargo clippy --locked --workspace --all-targets -- -D warnings

echo "[3/3] concurrent fmt + rest nextest"
cargo fmt --all -- --check &
PID_FMT=$!

CARGO_PROFILE_CI_TEST_OPT_LEVEL="${OPT_LEVEL}" \
  cargo nextest run --locked --profile "${NEXTEST_PROFILE}" --cargo-profile ci-test \
  --tool-config-file "demo:${JUNIT_DIR}/rest.toml" \
  -E 'not test(/cpu_guardrail_/)' &
PID_TEST=$!

wait "$PID_FMT"
wait "$PID_TEST"

echo ""
python3 scripts/ci_summary.py --junit-dir "${JUNIT_DIR}" --top 15
