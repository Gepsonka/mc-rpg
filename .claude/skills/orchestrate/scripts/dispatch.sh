#!/usr/bin/env bash
# Create a worktree for a GitHub issue and run a headless pi agent on it.
# Usage: dispatch.sh <issue-number>   (run in the background; it returns when the agent finishes)
source "$(dirname "$0")/common.sh"
require_issue "${1:-}"

if [[ -f "$STATE/rounds" ]]; then
  echo "issue #$ISSUE was already dispatched (state in $STATE). Use feedback.sh to continue, or cleanup.sh first." >&2
  exit 1
fi
mkdir -p "$STATE"
echo "reminder: arm the 40-minute agent check (CronList; if none pending, CronCreate a one-shot from scripts/next-check.sh with check-prompt.md): see SKILL.md" >&2
# A unique pi session id per dispatch: reusing an id after a failed or reset attempt can make the provider reject
# the first request (HTTP 400), so never reuse one.
SESSION_ID="issue-$ISSUE-$(date +%s)"
echo "$SESSION_ID" > "$STATE/session-id"

[[ "$(gh_ issue view "$ISSUE" --json state --jq .state)" == "OPEN" ]] || { echo "issue #$ISSUE is not open" >&2; exit 1; }

# Several dispatches may start at once; git refuses concurrent ref updates, so serialize this part.
lock="$ROOT/.orchestrator/.git-lock"
until mkdir "$lock" 2>/dev/null; do sleep 1; done
trap 'rmdir "$lock" 2>/dev/null || true' EXIT
git -C "$ROOT" fetch --quiet origin "$BASE"
if [[ ! -d "$WT" ]]; then
  mkdir -p "$WORKTREES"
  git -C "$ROOT" worktree add --quiet -b "$BRANCH" "$WT" "origin/$BASE"
fi
rmdir "$lock"
trap - EXIT

{
  echo "Implement GitHub issue #$ISSUE: $(gh_ issue view "$ISSUE" --json title --jq .title)"
  echo
  echo "Milestone: $(gh_ issue view "$ISSUE" --json milestone --jq '.milestone.title // "none"')"
  echo "Labels: $(gh_ issue view "$ISSUE" --json labels --jq '[.labels[].name] | join(", ")')"
  echo "Branch: $BRANCH (already checked out in this worktree, based on origin/$BASE)"
  echo
  echo "Project docs: README.md (vision, feasibility table, architecture, roadmap) and anything under docs/. Read only the sections the ticket needs."
  echo "Ignore the orchestrate skill under .claude/skills: it is for the main agent and you never dispatch, push, open PRs or merge."
  echo
  echo "--- Issue ---"
  gh_ issue view "$ISSUE" --json body --jq .body
  if [[ -f "$STATE/notes.md" ]]; then
    echo
    echo "--- Notes from the orchestrator ---"
    cat "$STATE/notes.md"
  fi
} > "$STATE/brief.md"

run_pi "$STATE/brief.md"
