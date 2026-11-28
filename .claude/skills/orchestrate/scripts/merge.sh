#!/usr/bin/env bash
# Merge a ticket's PR once it is safe, then clean up.
# Usage: merge.sh <issue-number> [--local-green]
#   default        every GitHub check on the PR must have passed (refuses with no checks, failing or pending ones)
#   --local-green  for a repo with no CI yet (or CI that cannot run) and only on the user's say-so: instead of CI,
#                  require that review.sh recorded reviewed-sha for exactly this pushed head, with $BASE merged in.
source "$(dirname "$0")/common.sh"
require_issue "${1:-}"
LOCAL_GREEN="${2:-}"

repo="$(gh_ repo view --json nameWithOwner --jq .nameWithOwner)"
pr="$(gh_ pr list -R "$repo" --head "$BRANCH" --state open --json number --jq '.[0].number // empty')"
[[ -n "$pr" ]] || { echo "no open PR for $BRANCH" >&2; exit 1; }

if [[ "$LOCAL_GREEN" == "--local-green" ]]; then
  git -C "$WT" fetch --quiet origin "$BASE" "$BRANCH"
  head_sha="$(git -C "$WT" rev-parse HEAD)"
  [[ "$head_sha" == "$(git -C "$WT" rev-parse "origin/$BRANCH")" ]] || { echo "branch head is not pushed" >&2; exit 1; }
  [[ -z "$(git -C "$WT" status --porcelain)" ]] || { echo "worktree has uncommitted changes" >&2; exit 1; }
  [[ "$head_sha" == "$(cat "$STATE/reviewed-sha" 2>/dev/null)" ]] || { echo "review.sh has not passed on $head_sha; run it first" >&2; exit 1; }
  git -C "$WT" merge-base --is-ancestor "origin/$BASE" HEAD || { echo "$BASE moved since the review; merge it into the branch and re-run review.sh" >&2; exit 1; }
  echo "local-green: review.sh passed on $head_sha with $BASE merged; skipping the CI gate"
else
  read -r total failing pending <<<"$(gh_ pr view "$pr" -R "$repo" --json statusCheckRollup --jq '
    [.statusCheckRollup | length,
     ([.[] | select(.conclusion != null and .conclusion != "SUCCESS" and .conclusion != "SKIPPED" and .conclusion != "NEUTRAL")] | length),
     ([.[] | select(.status != null and .status != "COMPLETED")] | length)] | @tsv')"
  if [[ "$total" == 0 || "$failing" != 0 || "$pending" != 0 ]]; then
    echo "PR #$pr not mergeable: $total checks, $failing failing, $pending pending" >&2
    exit 1
  fi
fi

if ! gh_ pr merge "$pr" -R "$repo" --squash --delete-branch > /dev/null 2>&1; then
  echo "gh pr merge failed (GraphQL?); using the REST API" >&2
  gh_ api -X PUT "repos/$repo/pulls/$pr/merge" -f merge_method=squash --jq .merged > /dev/null
  gh_ api -X DELETE "repos/$repo/git/refs/heads/$BRANCH" > /dev/null 2>&1 || true
fi
[[ "$(gh_ pr view "$pr" -R "$repo" --json state --jq .state)" == "MERGED" ]] || { echo "merge of PR #$pr failed" >&2; exit 1; }
echo "merged PR #$pr for issue #$ISSUE"

"$(dirname "$0")/cleanup.sh" "$ISSUE"
echo "issue #$ISSUE: $(gh_ issue view "$ISSUE" -R "$repo" --json state --jq .state)"
