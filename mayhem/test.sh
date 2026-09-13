#!/usr/bin/env bash
#
# mayhem/test.sh — RUN the prebuilt behavioral oracle (mayhem/oracle, built by
# build.sh) and emit a CTRF summary. This script only RUNS it; it does not compile.
#
# PATCH-grade oracle: at this backport's UPSTREAM commit the repo ships no
# assertion-based test suite of its own (its only inline #[cfg(test)] converts
# tests/*.svg and writes the output to disk without comparing it to anything —
# a no-op patch would still pass it). mayhem/oracle instead converts a fixed SVG
# with fixed Options and byte-compares the PDF against a committed golden fixture
# (mayhem/oracle/golden.pdf), plus asserts a known-malformed input is rejected.
set -uo pipefail
[ -n "${SOURCE_DATE_EPOCH:-}" ] || unset SOURCE_DATE_EPOCH
: "${SRC:=/mayhem}"
cd "$SRC"

emit_ctrf() {
  local tool="$1" passed="$2" failed="$3" skipped="${4:-0}" pending="${5:-0}" other="${6:-0}"
  local tests=$(( passed + failed + skipped + pending + other ))
  cat > "${CTRF_REPORT:-$SRC/ctrf-report.json}" <<JSON
{
  "results": {
    "tool": { "name": "$tool" },
    "summary": {
      "tests": $tests,
      "passed": $passed,
      "failed": $failed,
      "pending": $pending,
      "skipped": $skipped,
      "other": $other
    }
  }
}
JSON
  printf 'CTRF {"results":{"tool":{"name":"%s"},"summary":{"tests":%d,"passed":%d,"failed":%d,"pending":%d,"skipped":%d,"other":%d}}}\n' \
    "$tool" "$tests" "$passed" "$failed" "$pending" "$skipped" "$other"
  [ "$failed" -eq 0 ]
}

BIN="$SRC/mayhem-oracle-target/release/oracle"
[ -x "$BIN" ] || { echo "ERROR: $BIN missing — build.sh should have built it" >&2; emit_ctrf oracle 0 1; exit 1; }

OUT="$("$BIN" 2>&1)"; rc=$?
echo "$OUT"
# Exit code alone is reward-hackable (a neutered/no-op binary still exits 0):
# require the oracle's OWN success marker in its output too, so a process that
# never reaches the byte-compare (or reaches it without matching) is caught.
if [ "$rc" -eq 0 ] && printf '%s' "$OUT" | grep -q '^oracle: OK '; then
  emit_ctrf oracle 1 0
else
  emit_ctrf oracle 0 1
fi
