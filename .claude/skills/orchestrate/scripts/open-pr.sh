#!/usr/bin/env bash
# Push a ticket's branch and open its pull request (body from .orchestrator/issue-<n>/pr.md).
# Usage: open-pr.sh <issue-number> "<title>"
source "$(dirname "$0")/common.sh"
require_issue "${1:-}"
title="${2:?usage: open-pr.sh <issue-number> \"<title>\"}"
body="$STATE/pr.md"
[[ -f "$body" ]] || { echo "write $body first" >&2; exit 1; }

repo="$(gh_ repo view --json nameWithOwner --jq .nameWithOwner)"
git -C "$WT" push -u origin "$BRANCH" 2>&1 | tail -1
if url="$(gh_ pr create -R "$repo" --base "$BASE" --head "$BRANCH" --title "$title" --body-file "$body" 2>/dev/null)"; then
  echo "$url"
else
  echo "gh pr create failed (GraphQL); using the REST API" >&2
  gh_ api "repos/$repo/pulls" -f title="$title" -f head="$BRANCH" -f base="$BASE" -F body=@"$body" --jq .html_url
fi
