#!/usr/bin/env bash
# Run the review checks in a ticket's worktree and print a compact report.
# Usage: review.sh <issue-number> --prepare                          fetch, print commits and diff stat
#        review.sh <issue-number> --only static|tests                one mechanical part of the review
#        review.sh <issue-number> --pass-runtime "<what was tested>" record the in-game (runtime) part as passed
#        review.sh <issue-number> --waive-runtime "<reason>"         record it as waived (docs/tests/tooling only)
#        review.sh <issue-number> --finalize                         re-check whether every part passed for this commit
#
# The review has three mechanical PARTS and three reviewer VERDICTS (see SKILL.md, "Review by parts"):
#   static   committed, merges cleanly with the base, cargo fmt, cargo clippy, `cargo horizon-mod check` per mod
#   tests    cargo test per crate, `cargo horizon-mod build` for every mod (content mods need no compiler)
#   runtime  the orchestrator starts the mod in Horizon and plays through the acceptance criteria (SKILL.md);
#            recorded with --pass-runtime / --waive-runtime
# Verdicts (functionality, quality, tests) come from review subagents via review-verdict.sh.
# Once every part matches the current commit and base, and every verdict matches the ticket's own change set,
# reviewed-sha is written; that is what merge.sh --local-green checks.
source "$(dirname "$0")/common.sh"
require_issue "${1:-}"
PREPARE=""; ONLY=""; PASS_RT=""; WAIVE_RT=""; FINALIZE=""
shift
while [[ $# -gt 0 ]]; do
  case "$1" in
    --prepare) PREPARE=1 ;;
    --finalize) FINALIZE=1 ;;
    --only)
      shift
      ONLY="${1:-}"
      [[ "$ONLY" =~ ^(static|tests)$ ]] || { echo "--only expects static or tests" >&2; exit 2; }
      ;;
    --pass-runtime) shift; PASS_RT="${1:-}"; [[ -n "$PASS_RT" ]] || { echo "--pass-runtime needs a note" >&2; exit 2; } ;;
    --waive-runtime) shift; WAIVE_RT="${1:-}"; [[ -n "$WAIVE_RT" ]] || { echo "--waive-runtime needs a reason" >&2; exit 2; } ;;
    *) echo "unknown flag $1" >&2; exit 2 ;;
  esac
  shift
done

[[ -d "$WT" ]] || { echo "no worktree at $WT" >&2; exit 1; }
cd "$WT"
git fetch --quiet origin "$BASE"

VERDICT_KINDS=(functionality quality tests)
head_sha() { git rev-parse HEAD; }
base_sha() { git rev-parse "origin/$BASE"; }

# A part counts only for the exact commit and base it ran on.
part_ok() {
  [[ "$(sed -n 1p "$STATE/part-$1" 2>/dev/null)" == "$(head_sha)" ]] || return 1
  [[ "$(sed -n 2p "$STATE/part-$1" 2>/dev/null)" == "$(base_sha)" ]]
}
# The ticket's own change set, independent of where the base is: `git diff origin/base...HEAD` is relative to the
# merge base, so merging a newer base into the branch (without touching the ticket's own lines) leaves its patch-id
# unchanged. A reviewer verdict is about that change set; the mechanical parts must be rerun when the base moves.
own_patch_id() { git diff "origin/$BASE...HEAD" | git patch-id --stable | cut -d' ' -f1; }
verdict_ok() {
  local line recorded result
  line="$(sed -n 1p "$STATE/verdict-$1" 2>/dev/null)"
  recorded="$(echo "$line" | cut -d' ' -f2)"
  result="$(echo "$line" | cut -d' ' -f3)"
  [[ "$result" == "PASS" && -n "$recorded" && "$recorded" == "$(own_patch_id)" ]]
}

finalize() {
  local missing=() part kind
  for part in static tests runtime; do part_ok "$part" || missing+=("part:$part"); done
  for kind in "${VERDICT_KINDS[@]}"; do verdict_ok "$kind" || missing+=("verdict:$kind"); done
  if [[ ${#missing[@]} -gt 0 ]]; then
    echo "not ready to merge for $(head_sha | cut -c1-8) on $BASE $(base_sha | cut -c1-8): waiting for ${missing[*]}"
    return 1
  fi
  head_sha > "$STATE/reviewed-sha"
  base_sha > "$STATE/reviewed-base-sha"
  echo "All parts and verdicts passed at $(head_sha | cut -c1-8) with $BASE $(base_sha | cut -c1-8): reviewed-sha recorded. Merge when the PR is open."
}

if [[ -n "$FINALIZE" ]]; then finalize; exit $?; fi

if [[ -n "$PASS_RT" ]]; then
  printf '%s\n%s\npassed: %s\n' "$(head_sha)" "$(base_sha)" "$PASS_RT" > "$STATE/part-runtime"
  echo "runtime part passed for $(head_sha | cut -c1-8): $PASS_RT"
  finalize || true
  exit 0
fi
if [[ -n "$WAIVE_RT" ]]; then
  printf '%s\n%s\nwaived: %s\n' "$(head_sha)" "$(base_sha)" "$WAIVE_RT" > "$STATE/part-runtime"
  echo "runtime part waived for $(head_sha | cut -c1-8): $WAIVE_RT"
  finalize || true
  exit 0
fi

echo "== issue #$ISSUE, branch $BRANCH, round $(cat "$STATE/rounds" 2>/dev/null || echo '?'), head $(head_sha | cut -c1-8), $BASE $(base_sha | cut -c1-8)"
echo
echo "== commits"
git log --oneline "origin/$BASE..HEAD"
echo
echo "== diff stat"
git diff --stat "origin/$BASE...HEAD"
echo
echo "== uncommitted"
git status --short || true
echo
[[ -z "$PREPARE" ]] || exit 0
[[ -n "$ONLY" ]] || { echo "pass --only static or --only tests (or --prepare, --pass-runtime, --waive-runtime, --finalize)" >&2; exit 2; }

failed=0
check() {
  local name="$1"; shift
  local out
  if out="$("$@" 2>&1)"; then
    echo "PASS  $name"
  else
    echo "FAIL  $name"
    printf '%s\n' "$out" | tail -n 25 | sed 's/^/      /'
    failed=1
  fi
}
# Every directory holding a horizon-mod.toml is a mod; every Cargo.toml root (not under target/ or .horizon/) a crate.
# docs/ holds spike experiments (unbuilt examples kept as evidence), not real mods: they are never built or checked.
mod_dirs() { find . -name horizon-mod.toml -not -path './docs/*' -not -path '*/target/*' -not -path '*/.horizon/*' -not -path '*/node_modules/*' -exec dirname {} \; | sort; }
crate_dirs() { find . -name Cargo.toml -not -path './docs/*' -not -path '*/target/*' -not -path '*/.horizon/*' -exec dirname {} \; | sort; }
has_horizon_mod() { cargo horizon-mod --help > /dev/null 2>&1; }

if [[ "$ONLY" == "static" ]]; then
  check "committed (clean worktree)" test -z "$(git status --porcelain)"
  check "merges cleanly with $BASE" git merge-tree --write-tree HEAD "origin/$BASE"
  # docs/feasibility.md: every row of the table is one physical line with the same number of cells as the header.
  if [[ -f docs/feasibility.md ]]; then
    check "feasibility.md table rows well-formed" awk -F'|' '
      /^\| Subsystem/ { t=1; cols=NF }
      t && /^\|/ { if (NF != cols) { print "row at line " NR " has " NF-2 " cells, header has " cols-2; bad=1 } }
      t && !/^\|/ && NF { print "text inside the table at line " NR; bad=1 }
      t && !/^\|/ { exit }
      END { exit bad }' docs/feasibility.md
  fi
  for d in $(crate_dirs); do
    check "cargo fmt --check ($d)" bash -c "cd '$d' && cargo fmt --check"
    check "cargo clippy ($d)" bash -c "cd '$d' && cargo clippy --all-targets -- -D warnings"
  done
  if [[ -n "$(mod_dirs)" ]]; then
    if has_horizon_mod; then
      for d in $(mod_dirs); do check "cargo horizon-mod check ($d)" bash -c "cd '$d' && cargo horizon-mod check"; done
    else
      echo "FAIL  cargo-horizon-mod is not installed (cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod)"
      failed=1
    fi
  fi
fi

if [[ "$ONLY" == "tests" ]]; then
  for d in $(crate_dirs); do check "cargo test ($d)" bash -c "cd '$d' && cargo test"; done
  if [[ -n "$(mod_dirs)" ]] && has_horizon_mod; then
    # Content mods build with no compiler; code mods compile (native mods are built by the launcher at play time,
    # so --wasm is only used where the manifest has a [wasm] table).
    for d in $(mod_dirs); do
      if grep -q '^\[wasm\]' "$d/horizon-mod.toml"; then
        check "cargo horizon-mod build --wasm ($d)" bash -c "cd '$d' && cargo horizon-mod build --wasm"
      else
        check "cargo horizon-mod build ($d)" bash -c "cd '$d' && cargo horizon-mod build"
      fi
    done
  fi
fi

echo
if [[ "$failed" == 0 ]]; then
  printf '%s\n%s\n' "$(head_sha)" "$(base_sha)" > "$STATE/part-$ONLY"
  echo "Part '$ONLY' passed at $(head_sha | cut -c1-8)."
  finalize || true
else
  rm -f "$STATE/part-$ONLY" "$STATE/reviewed-sha" "$STATE/reviewed-base-sha"
  echo "Part '$ONLY' FAILED."
fi
exit "$failed"
