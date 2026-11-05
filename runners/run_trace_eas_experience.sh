#!/usr/bin/env bash
# Nexus runner: feed experience-evolved signal to trace EAS WITHOUT modifying trace/loom.
set -euo pipefail
NEXUS="/home/valentin/lab/nexus"; TRACE="/home/valentin/lab/trace"; RUNS="$NEXUS/runs"
[ -f "$RUNS/trace_evolve_feedback.json" ] || { echo "missing feedback; run camina_diverse6" >&2; exit 1; }
mkdir -p "$TRACE/data_eas"
cp "$RUNS/trace_evolve_feedback.json" "$TRACE/data_eas/experience_feedback.json"
cp "$RUNS/trace_experience_memory.json" "$TRACE/data_eas/experience_memory.json" 2>/dev/null || true
cp "$RUNS/trace_self_drive_diverse.json" "$TRACE/data_eas/experience_drive.json" 2>/dev/null || true
echo "staged experience feedback into $TRACE/data_eas/ (trace source untouched)"
cd "$TRACE"
timeout 180s cargo run --release --bin cycle 6 20000 noreuse 7 2 2>&1 | tail -60 || true
echo "--- staged at data_eas/experience_feedback.json; trace EAS attempted (bounded)"
