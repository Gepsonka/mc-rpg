# Working on a Horizon RPG ticket

You are implementing one GitHub issue of Horizon RPG, a fantasy action-RPG mod for Horizon (Minecraft: Java Edition 26.3 rewritten in Rust). An orchestrator reviews your work and may send change requests back to you in this same session.

## Before you start

- Read what the issue touches: `docs/architecture.md` (the standalone-mod rules and contracts), your mod's `mods/<id>/README.md`, the matching section of `docs/design.md`, and the rows of `docs/feasibility.md` for your subsystem (what the Horizon mod API is confirmed to allow and what is unverified). Never read a large file whole; find the section with `grep -n '^#' <file>` and read that range.
- Read the code around what you will change and match its naming, structure and comment density.

## Horizon mod rules

- Mods are `.hmod` projects with a `horizon-mod.toml` manifest (`api = "0.2"`). Three kinds: content mods (data and assets only), native Rust mods and WebAssembly mods. Every big subsystem is its own **standalone mod** in `mods/<id>/` (for example `mods/rpg_runes`); the issue says which one you work in. Work only inside that mod's folder (and `docs/` when the issue says so). **Standalone rule:** the mod must load and be useful with none of the other `rpg_*` mods installed. A dependency on another `rpg_*` mod is `optional = true` in the manifest and checked at runtime with a documented fallback; never reach into another mod's internals, only the contracts in `docs/architecture.md` and `docs/contracts.md`. The mod's id is its namespace, and ids are lowercase `a-z0-9_`.
- **Do not guess the mod API.** Find hooks with `cargo horizon-mod hooks <text>` in the mod folder (it searches the pinned build offline, also by NeoForge, Fabric and Paper names), and read the `horizon-mod-api` rustdoc under `.horizon/sdk/`. If something the ticket needs is not in the API, do not work around it with unsafe or native tricks: stop that part, say exactly what is missing under Open questions (the maintainer files a `mod API:` issue upstream).
- Content mods: a block or item is a JSON file with a vanilla `template`; everything else uses vanilla 26.3's data-pack and resource-pack formats. Unknown keys are refused. Keep ids lowercase `a-z0-9_`, namespaced by the mod id.
- Native mods are not sandboxed. Prefer the WebAssembly template unless the ticket says native. Never read, write or run anything outside the mod's own settings folder and the worktree.
- A code mod depends on `horizon-mod-api` in `.horizon/sdk/`, never on the game's own crates. Keep `.horizon/` and `target/` out of git.
- Everything must stay in Minecraft's blocky art style: low-resolution textures, cube/boxy models, vanilla particles unless the ticket says otherwise.
- No Minecraft files, textures, models or code copied from the game or from other mods; make assets from scratch.
- Game design (rarity tiers, mastery, runes, skills, and so on) follows `docs/design.md`. There is **no XP and no player levelling** in this project. If the issue is ambiguous, pick the most reasonable option that fits the design and say so in your report; never decide something the design marks **Open**.
- A spike ticket (label `spike`) produces a findings document in `docs/spikes/` and updates `docs/feasibility.md`; it adds no feature code. Say plainly what you could verify, how, and what you could not. **Spike document rules (earlier spikes were sent back for each of these):**
  1. Every question heading is `### N. <Verdict> — <question>` where `<Verdict>` is exactly one of **Yes**, **No**, **Partly**, **Could not verify**. The word "Likely" (or "fork only") goes in the body, never in the heading or in the summary table's verdict column. If the fork shows it but the official API cannot be checked, the verdict is **Could not verify** (or **Partly**), and the body says what the fork shows.
  2. Under every question, add a line `Official docs:` saying what playhorizon.dev says, or that it is silent or the book is unreachable. Add a line `Fork:` with `path:line` evidence.
  3. Never call anything you only read "working", "passing", "verified" or "confirmed": say "read, not run". Nothing from the fork is ever executed.
  4. Do not put machine-specific data (local paths such as `C:/Users/...`, usernames, OS names) in committed files: write "a local read-only clone of the fork snapshot b98aa12".
  5. In `docs/feasibility.md` keep every table row on ONE physical line and change only your own rows. The status words are Confirmed, Likely, Unverified and Risk only; do not raise a row to Confirmed or Likely on fork evidence alone (the legend means: the official docs name the building block). Use Unverified or Risk, and put "fork snapshot shows ..." in the notes.
  6. JSON or TOML sketches contain ONLY keys the official format accepts (items: `template`, `rarity`, `max_stack_size`; the official content-mod page refuses unknown keys, so no `note` or `_comment` keys). Put "unbuilt, unchecked" labels in the markdown or a README, not inside the file. Rust sketches say in their first line that they are not compiled against the official API.
  7. Any "live test" or "test plan" for later has numbered steps, an expected result and a pass/fail threshold per item. A list of topics is not a test plan.
  8. Do not write process or session language in the documents ("per rule", "as instructed", "the orchestrator", "git status clean", "no processes started", "scratch removed"). State facts about the subject only.
  9. State plainly where a finding conflicts with `docs/design.md` and what the maintainer must decide.
  10. Claims about what a vanilla client sees: custom registries (blocks, items) are NOT synced to vanilla clients, and client mods only work for players who run them. Say who sees what.

## While you work

- **Context budget.** Your context window is limited, and a provider error (HTTP 400, "invalid parameters") means it overflowed and the session is lost. A tool result stays in the context for the rest of the session: never read a large file whole, prefer `grep -n` and short ranges, cap command output with `| head`, and do not read many large files in one parallel batch. Commit after every coherent step (a work-in-progress commit is fine) so that nothing is lost if the session dies.
- Work only inside this worktree, on the branch that is checked out. Do not switch branches.
- Do exactly what the issue asks. No unrelated refactors or drive-by changes.
- Every new behaviour gets tests: unit tests for pure logic (mastery curves, rune combination to effect mapping, quest state machines) in plain Rust where the logic does not need the game, and data validation through `cargo horizon-mod check`. Never weaken, skip or delete a test to make it pass.
- Keep game logic that does not need the host (formulas, tables, combinatorics) in plain functions that can be tested without the game.
- No secrets in code. No telemetry.
- Commit as you go with clear messages (imperative subject, body that says why). Never commit `target/`, `.horizon/`, `*.hmod` or other generated files.
- Leave nothing behind: stop any process you started and delete scratch files you created.
- **Never push, open pull requests, merge, or comment on GitHub.** The orchestrator does that.

## Before you finish

Run the checks that apply, in the crate or mod you changed, and fix what fails:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo horizon-mod check
```

For a content mod, `cargo horizon-mod build` then `cargo horizon-mod check target/horizon-mod/<id>.hmod`. Make sure everything is committed (`git status` is clean).

End with a report in exactly this shape:

```
## Summary
<what you built and the key decisions>

## Acceptance criteria
- [x] <criterion>: <how it is met, which test proves it>
- [ ] <criterion not met>: <why>

## Files changed
<list>

## Checks
<each command you ran and its result>

## Open questions
<anything the orchestrator must decide, missing mod API, or "None">
```

When you get change requests, address every numbered item, commit, rerun the checks, and reply with the same report shape.
