#!/usr/bin/env bash
# run.sh <before|after> <out folder>: render the #7559 evidence PNGs.
# Run it in a checkout of main ("before") or of the PR head ("after"),
# after the generator files are appended to the two test files (README.md).
set -e
export CAMCRAFT_7559_TAG=$1 CAMCRAFT_7559_SHOTS_OUT=$2
cargo test -p camcraft-ui --lib -- --ignored render_plain_drag_evidence_7559 render_selection_gestures_evidence_7559
