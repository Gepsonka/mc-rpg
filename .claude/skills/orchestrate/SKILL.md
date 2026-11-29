---
name: orchestrate
description: Orchestrate Horizon RPG implementation. Delegate GitHub issues to Muse Spark 1.3 pi coding agents (xhigh effort) running headless in separate git worktrees, review and test their work with Claude Sonnet subagents and in-game, send change requests back to the same agent, then open a PR and merge it. Use when the user asks to implement, delegate, dispatch or work through tickets/issues/the roadmap with pi agents, or says "orchestrate".
---

# Orchestrate tickets with pi agents

You are the orchestrator, and you run as **Claude Sonnet**. You do not write the feature code yourself. You pick tickets, brief a pi agent per ticket, start it headless, review and test what it produces (with Sonnet review subagents and your own in-game test), send it back until it is right, then ship it: PR, checks, merge.

- **Coding agents:** `opencode-go/muse-spark-1.3-contributor` (Muse Spark 1.3) in the pi harness, headless (`pi -p`), thinking level **xhigh**. Set in `scripts/common.sh` (`PI_MODEL`, `PI_THINKING`; `ORCH_THINKING` overrides the level). Do not switch models per ticket. If the model is unavailable (`pi --list-models muse`), stop and tell the user rather than falling back to another one.
- **Reviewers:** Claude Sonnet subagents (`subagent_type: "general-purpose"`, `model: "sonnet"`).
- **Tester:** you, in the game (see "Runtime test").

Scripts live in `.claude/skills/orchestrate/scripts/` and need Git Bash (they are bash scripts; on Windows run them through the Bash tool). State for each ticket lives in `.orchestrator/issue-<n>/` (gitignored). Worktrees live next to the repo in `../mc-rpg-mod-worktrees/issue-<n>` on branch `pi/issue-<n>`. The default base branch is `main` (`ORCH_BASE` to change it).

Prerequisites: the repo has a GitHub remote `origin` and the `gh` CLI is logged in; `pi` is on the PATH; Rust and `cargo-horizon-mod` are installed (`cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod`) for the checks.

## GitHub access on this machine

If a `GITHUB_TOKEN` environment variable is set it may be read-only. The scripts already call `gh` as `env -u GITHUB_TOKEN gh` so the keyring login is used; do the same for any `gh` command you run that writes.

## 1. Pick tickets

1. Always read each issue's title and body before writing its notes; never infer an issue from its number.
2. Work in the order of `docs/roadmap.md` (the GitHub milestones M0 to M7): the M0 spikes first, because their answers (item data, entities, client rendering, world generation) decide how later tickets are built. Skip issues that are closed, labeled `decision`, `epic` or `blocked: *` (for example `blocked: tooling`: the mod build loop is not available yet; `blocked: api`: upstream support is missing), already have an open PR, or already have a `.orchestrator/issue-<n>/` folder that is not archived. Each mod has an `epic` issue and a `mod: <id>` label; implementation tickets are written when the mod's milestone starts.
3. Confirm the batch with the user before dispatching, unless they already named the tickets.

**Parallelism**
- Run at most 3 agents at once.
- Each ticket is scoped to one standalone mod (`mods/<id>/`) or to `docs/`, so tickets for different mods can run in parallel. Never run two agents in parallel on the same mod, or on the same file in `docs/` (for example `docs/feasibility.md`: spikes that both update it are run one after another, or told to append only their own rows).
- A ticket that depends on a Phase 0 answer waits for that ticket's merge.

## 2. Dispatch

For each ticket, run the dispatch script **in the background** (`run_in_background: true`). It returns when the agent finishes, and you are notified then.

```bash
.claude/skills/orchestrate/scripts/dispatch.sh <issue-number>
```

The script:
- creates the worktree from `origin/main`;
- writes the brief (issue title, body and acceptance criteria, plus `.orchestrator/issue-<n>/notes.md` if you wrote one);
- runs `pi -p --model opencode-go/muse-spark-1.3-contributor --thinking xhigh` headless with `agent-brief.md` as the appended system prompt and a fixed session id, so feedback later reaches the same agent with its context.

Add extra guidance for one ticket by writing it to `.orchestrator/issue-<n>/notes.md` before dispatching; the brief includes it. Use this for decisions the issue leaves open, for files to stay out of, and for which README rows (2.3) the ticket depends on.

Check on agents at any time with `.claude/skills/orchestrate/scripts/status.sh`. Never poll in a loop. Wait for the background-task notification.

A run that makes no progress (its session and log stop growing) for 20 minutes is killed and retried once in a fresh session (`ORCH_STALL_SECONDS`). Even so, check `status.sh` whenever no notification has arrived for a long time.

## The 40-minute check timer (always armed)

The main agent must never lose track of the pi agents. **Whenever you dispatch an agent or send feedback, make sure a check timer is armed**, and re-arm it at the end of every check:

1. Call `CronList`. If a one-shot check job is already pending, you are done.
2. Otherwise run `.claude/skills/orchestrate/scripts/next-check.sh` (prints the cron expression 40 minutes from now) and call `CronCreate` with `recurring: false`, that expression, and as the prompt the whole text of `.claude/skills/orchestrate/check-prompt.md`.
3. When the timer fires, the prompt tells you to inspect every ticket, unstick or restart agents, review finished ones, log the result in `.orchestrator/progress.md`, and arm the next timer.

The timers live in the session: after a restart, or whenever `CronList` is empty and agents exist, arm one first thing. Change the interval only with the user's say-so (`ORCH_CHECK_MINUTES`).

## 3. Review by parts

Orchestration (briefing agents, feedback, merging the base, PRs, merging) stays with you. Review is outsourced to Sonnet subagents, one per part, and you run the in-game test. Per finished ticket:

1. Merge `origin/main` into the worktree (resolve conflicts keeping both sides' intent), push it, then run `scripts/review.sh <n> --prepare` once (fetch, commits and diff stat).
2. Spawn three subagents in ONE message with the Agent tool (`subagent_type: "general-purpose"`, `model: "sonnet"`), one per part. Each prompt is short: *"You are the `<kind>` reviewer for Horizon RPG ticket #N. Read `<repo>/.claude/skills/orchestrate/reviewers/common.md` and then `<kind>.md` in the same directory and follow them exactly. Repository root: `<repo>`. Worktree: `<repo>-worktrees/issue-N`; state: `<repo>/.orchestrator/issue-N`. Extra context: <anything special about the ticket>."* The parts:
   - `functionality`: acceptance criteria and your decisions, design and Horizon API conformance, server-side trust, duping and save-corruption risks, native-code safety. Verdict kind `functionality`.
   - `quality`: runs `review.sh <n> --only static` (fmt, clippy, `cargo horizon-mod check`), then reads the diff for clean code, conventions and docs. Verdict kind `quality`.
   - `tests`: runs `review.sh <n> --only tests` (cargo test, mod builds), diagnoses failures, and judges whether the new tests prove the acceptance criteria. Verdict kind `tests`.
3. While they work, run the runtime test yourself (below).
4. The subagents' final reports arrive as notifications. Read them and decide: any BLOCKER or MAJOR goes back to the coding agent with `feedback.sh` (merge the findings into one numbered message, quote paths and reproductions). A reviewer's FAIL can be overridden only with a reason, by recording the verdict yourself: `scripts/review-verdict.sh <n> <kind> PASS "orchestrator accepted: <reason>"`.
5. `review.sh` writes `reviewed-sha` (what `merge.sh --local-green` checks) once the mechanical parts (static, tests, runtime) match the current commit AND the current `main`, and the three verdicts match the ticket's OWN change set (the patch-id of `git diff origin/main...HEAD`). When `main` moves, merge it into the branch and rerun `--only static` and `--only tests` yourself; the verdicts survive as long as the merge did not change the ticket's own lines. A push by the coding agent that changes the ticket's own diff voids the verdicts: spawn the reviewers again.
6. Run at most two tickets' reviews at once. Reviewers are read-only on the worktree.

### Runtime test

Once the mechanical parts pass, test the change in Horizon as a player would, with a build of the worktree's mod(s). Do this after every agent round, before you decide.

1. Content mods: in the Horizon launcher put `--dev-mod "<worktree>/<mod folder>"` in Game arguments, or use `cargo horizon-mod run --game <path>`. Code mods: `horizon-launcher native-build <worktree>/<mod folder> --instance "<test instance>" --trust-native-code` (native, only after you have read the diff for what it does), or a WebAssembly build copied into `horizon-mods/` with `mod.<id>:true` in `horizon-mods.txt`.
2. Drive the game. Horizon documents an agent control API (`horizon-ctl` and its MCP server, 96 commands to watch and play, marked *preview*); use it where it works, and the built-in browser or computer-use only if the user asks. Walk through every acceptance criterion: the happy path, then edge inputs, a second player where relevant, a relog to check that data persisted, and the game log for mod errors (the Mods screen shows the reason a mod failed to load).
3. Write what you tested and saw in `.orchestrator/issue-<n>/runtime-test.md` and record it: `scripts/review.sh <n> --pass-runtime "<what you tested>"`. For a change that cannot affect the game (docs, tooling, pure unit-tested logic with no hook wiring) record `--waive-runtime "<reason>"` and say so in the PR.
4. Anything broken goes into the change request.
5. Stop the game and any server you started.

### Not satisfactory: send it back

Write specific, numbered change requests. Each one names the file, what is wrong, and what done looks like. Then send them to the same agent in the background, with the text on stdin (a heredoc):

```bash
.claude/skills/orchestrate/scripts/feedback.sh <issue-number> <<'EOF'
1. rpg-core/src/mastery.rs: level thresholds are computed with floats, so level 10 is reached at 99.99 XP. Use integer thresholds and add a boundary test.
2. ...
EOF
```

Review again when it finishes. After **3 rounds** that still are not satisfactory, stop and report to the user: what is still wrong, and whether to take it over, re-scope the ticket, or drop it.

### Satisfactory: ship it

1. Write `.orchestrator/issue-<n>/pr.md` yourself: a summary of what changed and why; how it was tested (the review parts and the runtime test); anything the reviewer should look at; `Closes #<n>`; the attribution line as the last line. Then:

   ```bash
   .claude/skills/orchestrate/scripts/open-pr.sh <issue-number> "<issue title>"
   ```

   The agent never pushes; this script pushes the branch and opens the PR.
2. Wait for CI if the repo has a workflow. In the Claude desktop app, bind the PR with the `ccd_pr` tools and read checks with `get_status`; do not poll. Elsewhere run `scripts/watch-ci.sh <issue-number>` once in the background. If CI fails, send the agent a change request with the log excerpt (this counts toward the 3 rounds).
3. **Merge only when every check has passed**, or, while the repo has no CI and only because the user said so, with `merge.sh <n> --local-green` (it requires `reviewed-sha` for exactly the pushed head with `main` merged in). Never merge with failing or pending checks, never use `--admin`, never bypass branch protection.

   ```bash
   .claude/skills/orchestrate/scripts/merge.sh <issue-number>
   ```

   `merge.sh` squash-merges, deletes the branch and runs `cleanup.sh` (worktree, local branch, archived logs). After every merge `main` moves, so each other queued ticket must merge it and run the mechanical parts again.
4. Dispatch the next ticket.

## Rules

- You review and ship; the agents write code. Small fixes during review also go through the agent, so its session stays consistent. The one exception is a typo-level fix that the user tells you to make.
- One ticket, one worktree, one branch, one PR.
- Never force-push to `main`, never push to `main` directly, never merge a PR that is not green.
- Native mods are not sandboxed: read the diff of any native code before building it on your machine, and never run a native build of a branch whose diff you have not read.
- Ask the user before: dispatching tickets they did not name; closing or re-scoping an issue; any action outside this repository.
- Report progress in short lines: which tickets are running, which are in review, which PRs are open or merged, and what is blocked and why.
