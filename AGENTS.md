# AGENTS.md — CnCRemasteredRustMigration

Repo-specific restraints. Generic advice omitted; follow this file over habit.
If this file conflicts with a direct user instruction, user instruction wins.

## 1. Layout — what lives where

1. MUST treat `rust/` as the Rust workspace. One crate per migrated module
   under `rust/cnc_<module>/` (plus `_td` / `_w32` variants where they exist).
2. MUST treat `cpp/extracted/` as extracted original EA C++ source, one
   directory per module. Variants are distinct modules: base, `_td`
   (Tiberian Dawn), and `_w32` are NOT interchangeable. Never merge them.
3. MUST treat `cpp/harness/` as the C++ side of the differential harness.
   `cpp/harness/run.sh` runs it. Do not edit harness code to make a Rust
   result pass; fix the Rust side or report the mismatch.
4. MUST treat `tools/` as the migration pipeline home. Per module the
   triplet is `tools/prepare_<module>.py`, `tools/patch_<module>_output.py`,
   `tools/regen_<module>.sh`. Generated output is produced by running the
   triplet, never by hand-editing generated files (see §4).
5. MUST treat `docs/hybrid-migration.md` as the canonical pipeline document.
   If pipeline practice changes, update that file; do not invent a second
   pipeline description elsewhere.
6. MUST treat `README.md` as the single status document (what is migrated,
   what state each part is in).
7. MUST treat `TODO.md` (uppercase, repo root) as the single backlog.
   `todo.md` and `tasks.md` do NOT exist. MUST NOT create them, and MUST NOT
   create any other root-level backlog or notes file.
8. MUST treat `scripts/ci-local.sh` as the sole CI gate. There is no other
   CI. A change is not "CI green" unless that script ran.
9. MUST treat `CnC_Remastered_Collection/` as a vendored, independent git
   clone (its own `.git`). Read-only reference. MUST NEVER commit it, edit
   it as port source, or copy files out of it into tracked paths without
   going through the `cpp/extracted/` pipeline.
10. MUST treat `.agents/plugins/` as tracked agent/skill configuration.
    Do not gitignore it, move it, or edit skills unless the task is about
    the skills themselves.
11. MUST keep the repo root to this exhaustive allowlist — nothing else
    may live at root:
    - Files: `.gitignore`, `README.md`, `TODO.md`, `AGENTS.md`.
    - Dirs: `.agents/`, `cpp/`, `docs/`, `rust/`, `scripts/`, `tools/`.
    - Plus `.git/` (system) and `CnC_Remastered_Collection/` (vendored
      clone, §1.9).
    The workspace manifest lives in `rust/`; a stray root `Cargo.toml` /
    `Cargo.lock` is a violator (§3), not an allowed "manifest".
    Kept-on-disk exceptions (§3.6, §4.1) — ignored local/agent state, not
    tracked root entries, and not to be deleted, moved, or committed
    without explicit instruction: `local/`, `measure_units/`, `.omo/`,
    `.autohand/`, `.harn/`, `skills/`.
    MUST put new documentation under `docs/` only (§5.6).
12. MUST consult the repo skills under `skills/cnc/` before session work:
    - `session-bootstrap` — startup read order (Boulder, ledger, branch),
      worktree placement + the four-`../` depth gotcha, vendored-crate
      collision trap, game-asset ground truth (incl. RA archive encryption).
    - `worker-brief-contract` — worker brief contents, DoneClaim /
      AdversarialVerify JSON shapes, artifact paths, yield requirement.
    - `visual-qa` — capture + vision-verify loop; operational companion to
      §6.11.
    - `model-routing` — agnes tier behavior, 429 backoff + serialization
      discipline, silent-end diagnosis.
    - `remastered-modding-manual` — distilled facts from the community
      field manual (archive flag combos incl. plaintext-with-flags RA
      archives, RA Blowfish key chain, TD iconset header difference, HD vs
      classic pipeline split). Secondary ground truth: vendor source
      outranks it; cite the page when a fact comes from here.
    - `launcher-rendering` — how `rust/cnc_launcher` renders classic TD
      terrain today (wgpu/egui surface, 216-row template registry, theater
      MIX blob resolution, palette, fit-to-window scaling) plus the traps
      from the wgpu switch. Read before any launcher render work.
    The installed (tracked) copies live in
    `.agents/plugins/cnc-dev-skills/skills/`. `skills/cnc/` is the single
    authoring surface: update there, re-copy into the plugin, verify with
    `diff -q` — never edit the two independently.

## 2. Git discipline

1. MUST inspect `git status` before editing. Know what is already dirty
   before touching anything.
2. MUST work on a feature branch (e.g. `feat/...`). MUST NEVER commit
   directly to `main`.
3. MUST preserve unrelated dirty work. This repo normally carries 2000+
   modified files. Dirty files are not yours to clean, revert, or "fix"
   unless the task names them.
4. MUST NOT run `git stash`, `git reset`, `git clean`, `git checkout -- .`,
   or any other destructive git command without explicit user authorization
   naming the operation.
5. MUST NOT stage or commit files outside the assigned scope. Blanket
   `git add -A` / `git add .` is forbidden.
6. MUST make commits selectively through the eval `commit` namespace
   (`d = await commit.draft()`, then `await d.commit(subject, body)`),
   which captures only lines the current agent wrote. Do not use raw
   `git add` / `git commit` for shared-worktree commits.
7. MUST run `git diff --check` before committing and fix whitespace errors
   in your own lines. Do not fix whitespace in unrelated dirty files.
8. MUST NOT push without an explicit user request to push.
9. MUST NOT amend, rebase, or force-push shared history without explicit
   authorization.
10. MUST check `git diff --cached --shortstat` before committing to confirm
    exactly the intended files are staged — no more, no fewer.
11. MUST leave other agents' staged files staged and untouched. If staged
    files exist that you did not stage, they belong to someone else.
12. MUST report pre-existing staged/dirty state as found; never silently
    absorb it into your commit.

## 3. Root hygiene

1. Root MUST match the §1.11 allowlist exactly: files `.gitignore`,
   `README.md`, `TODO.md`, `AGENTS.md`; dirs `.agents/`, `cpp/`, `docs/`,
   `rust/`, `scripts/`, `tools/`; plus `.git/` and
   `CnC_Remastered_Collection/`. Kept-on-disk exceptions are §3.6 only.
2. Root banlist — MUST NOT create at root: `gen_*.rs`, `lib_*.rs`, `*.o`,
   `*.bak`, `*.log`, `*.pyc`, `local/`, `logs/` as a persistent dir,
   `src/`, `target/`, stray `Cargo.toml` / `Cargo.lock` (the workspace
   manifest lives in `rust/`), scratch `*.md` / `*.py` / `*.sh` / `*.txt` /
   `*.rs`, empty dirs, and new agent-state dirs without a `.gitignore`
   entry first. Existing `local/` is a §3.6 kept exception, not a licence
   to recreate or extend it.
3. Scratch routing — MUST route by kind, never to root:
   - Pipeline scripts → `tools/` as the named `prepare_` / `patch_` /
     `regen_` triplet (§1.4, §11).
   - Throwaway scripts and output → `/tmp`, or a gitignored path under
     `tools/` or a crate `target/`; deleted at task end (§3.7).
   - Docs → `docs/` only (§1.11, §5.6).
   - Code → a `rust/` crate dir or `cpp/extracted/` via pipeline only.
4. Existing root `gen_*.rs` / `lib_*.rs` files are gitignored local output.
   They MUST NOT be tracked, and MUST NOT be deleted unless the task
   explicitly says to delete them (a root-cleanup instruction naming
   them counts; a general tidy-up does not).
5. MUST verify a file is ignored, regenerable, or empty before deleting it.
   Untracked does not mean disposable: untracked real work stays.
   Abort and report any target that is now tracked, non-empty, or
   unignored.
6. MUST NOT delete `measure_units/`, `rust/target/`, `local/`, `.omo/`,
   `.autohand/`, `.harn/`, `skills/`, or any path listed in §4 as
   keep-on-disk unless the task explicitly names it for deletion.
   `measure_units/` stays on disk per §4.1.
7. Temporary scripts MUST be deleted when the task ends, unless they were
   promoted into `tools/` as a named pipeline step (`prepare_` / `patch_` /
   `regen_`).
8. Task-end root check (MUST, before reporting done): compare `ls -A` at
   root against the §1.11 allowlist; run root-scoped
   `git status --short --ignored`; remove or move every violator to its
   §3.3 route; `rmdir` empty dirs (verify `find dir -type f` empty first);
   report kept exceptions (`local/`, `measure_units/`, `.omo/`,
   `.autohand/`, `.harn/`, `skills/`) explicitly. No silent exceptions.

## 4. Generated output policy

1. `measure_units/` MUST NEVER be tracked. It is gitignored local output.
   Keep it on disk; do not commit it, do not delete it without instruction.
2. `cpp/extracted/*/hierarchy.json` and `cpp/extracted/*/bitfields.json`
   MUST NEVER be tracked unless the user explicitly says otherwise. They
   are gitignored generated artifacts.
3. `rust/target/` and root `target/` MUST NEVER be tracked. Build output
   is regenerable by definition.
4. Root `/gen_*.rs` and `/lib_*.rs` MUST NEVER be tracked (gitignored).
5. Generated Rust/C++ sources MUST be produced only via the regen pipeline
   (`prepare_` → `patch_` → `regen_` triplet in `tools/`). To change
   generated output, change the pipeline step and re-run it. MUST NOT
   hand-edit generated output as the fix; a hand edit that the next regen
   overwrites is not a fix.
6. MUST NOT commit generated files that the pipeline can reproduce, unless
   the repo already tracks that exact path and the task is a regen.
7. When a regen changes output, the diff MUST be attributable to the
   pipeline change. Unexplained generated diffs are a stop-and-report, not
   a commit.
8. `tools/__pycache__/`, `*.pyc`, `*.o`, `*.log`, `logs/` are regenerable
   local output. They MUST NOT be tracked (all gitignored).

## 5. Documentation — single source per topic

1. Status lives in `README.md` only. Do not duplicate status into other
   docs, code comments, or new files.
2. Backlog lives in `TODO.md` (uppercase) only. Do not create `todo.md`,
   `tasks.md`, or any parallel backlog.
3. Pipeline definition lives in `docs/hybrid-migration.md` only.
4. The three audit documents have distinct jobs. Do not merge or duplicate
   them into each other:
   - `docs/MODULE_CENSUS.md` — inventory: which modules exist and counts.
   - `docs/MODULE_PAIR_AUDIT.md` — pairing: original C++ module ↔ Rust
     crate correspondence and coverage.
   - `docs/MODULE_SHAPE_AUDIT.md` — shape parity: structural comparison of
     paired modules (types, fields, functions, layout).
5. MUST NOT delete `docs/MODULE_SHAPE_AUDIT.md` or any other existing
   `docs/` document unless the task explicitly names it.
6. New docs MUST go under `docs/`. MUST NOT create documentation at repo
   root (other than the §1.11 exceptions) or inside `rust/` crates.
7. When a doc's numbers change (module counts, crate counts, harness
   results), update the owning doc in §5.4 / `README.md` / `TODO.md` in the
   same change. Stale counts in the owning doc are a defect.
8. Docs MUST state only verified facts. A doc claim about a build, test, or
   harness result MUST name the command that produced it or be removed.
9. Keep docs terse and imperative. No session narratives, no work logs, no
   "what I did today" entries in tracked docs.

## 6. Build and test — claim only what ran

1. The CI gate is `scripts/ci-local.sh`. "CI passes" means that script ran
   and exited 0. Nothing else counts as CI.
2. Differential parity is checked via `cpp/harness/run.sh`. Full-repo
   reproduction is `tools/reproduce_all.sh`.
3. Per-crate checks use `cargo test` scoped to the crate(s) the change
   touches. Run the smallest check that proves the claim; do not run the
   whole workspace to prove a one-crate change.
4. These states are distinct and MUST NOT be conflated in reports, docs,
   or commit messages: implemented ≠ built ≠ tested ≠ validated ≠
   committed ≠ pushed. State the exact furthest state actually reached.
5. MUST NEVER claim a check passed that was not run in this session.
   "Should pass" is not a result. If a check was not run, say so.
6. MUST NOT run builds, tests, or harness runs that the assignment did not
   ask for when a coordinating agent owns verification. Run what the task
   specifies; name the checks for the owner to run.
7. A failing check in files you did not touch is pre-existing: report it
   with the exact error line, do not fix it silently, do not hide it.
8. Fixes MUST land at the root cause (pipeline step, source module, or
   harness), including every directly affected caller. No symptom
   suppression: no special-casing input, no blanket error swallowing, no
   disabling the check that caught the bug.
9. New tests MUST catch plausible consumer-visible bugs: deterministic,
   isolated, safe to run in the full suite. MUST NOT add tests that only
   assert wiring, source text, incidental defaults, or that code merely
   does not throw.
10. Tests broken by an intended behavior change MUST be updated to the new
    behavior or deleted if they pinned the old mutable contract. MUST NOT
    re-pin old behavior to make the suite green.
11. UI/visual verification of the launcher, editor, or game windows uses
    `scripts/screenshot_window.sh` (Hyprland: hyprctl + grim + magick;
    pattern arg matches window title/class, `-l` lists, `-a` captures all).
    It is a manual/agent verification tool — `scripts/ci-local.sh` does not
    run it (no display in CI). Captures land in `tools/shots/`, gitignored
    (§3.3); cite the image path as evidence and state the pixel size that
    proves what was captured. MUST NOT commit captures. MUST launch the
    binary first (`cargo run -p cnc_launcher`) and quote the capture against
    the window geometry `hyprctl clients` reports; a capture of nothing is
    not evidence.

## 7. Subagents and parallel work

1. Every subagent MUST have explicit file ownership before editing. Files
   not named in the assignment are read-only for that agent.
2. MUST NOT edit the same file concurrently with another agent. If two
   tasks need the same file, sequence them or assign one owner.
3. Exactly one integration owner merges subagent results, resolves
   conflicts, and owns the final verification pass. Subagents report;
   the owner integrates.
4. Subagent reports MUST name: files changed, checks run with exact
   results, and anything left unverified. No silent scope narrowing.
5. A subagent that finds work outside its assignment MUST stop at the
   boundary and report it to the owner, not absorb it.
6. Parallel subagents MUST NOT each run the full build/test suite. The
   integration owner runs verification once, after all lanes land.

## 8. Safety

1. MUST NOT commit secrets. `.env`, `.env.*` (except `.env.example`),
   `*.pem`, and `*.key` are gitignored and MUST stay that way.
2. MUST NOT run destructive git operations (§2.4) or delete untracked work
   (§3.5) without explicit authorization naming the target.
3. MUST NOT edit files under `CnC_Remastered_Collection/` (§1.9) or any
   other nested independent repository.
4. Before any deletion, MUST verify the target is ignored, regenerable, or
   empty, and MUST record what was deleted.
5. MUST NOT use `sudo`, MUST NOT modify anything outside the repo, and MUST
   NOT install packages unless the task explicitly requires it.
6. When unsure whether a path is safe to touch, treat it as unsafe: read
   only, report, and let the owner decide.

## 9. Migration parity (1:1 rule)

1. The goal is closest possible 1:1 parity with the original C++: same
   module boundaries, same public shape, same observable behavior.
2. MUST NOT invent Rust-side abstractions that have no C++ counterpart
   without recording why in the owning audit doc (§5.4).
3. MUST NOT drop C++ behavior (error paths, edge cases, ordering) silently.
   A deliberate deviation MUST be documented in the owning audit doc.
4. RA, TD, and `_w32` variants MUST be migrated and audited separately.
   Parity in one variant proves nothing about the others.
5. "Module migrated" means: pipeline triplet exists, generated output
   builds, per-crate tests pass, and harness parity is checked or its
   absence is explicitly reported. Anything less MUST be reported as
   partial, with the missing step named (§6.4).

## 10. Commit messages

1. Subject MUST be imperative and scoped: `<type>(<module>): <what>`, type
   one of `feat`, `fix`, `docs`, `tools`, `harness`, `chore`. Example:
   `fix(cell): correct row-major index in tile lookup`.
2. Body MUST state: what changed, why, and the exact checks run with their
   results (command + outcome). The §6.4 state reached (implemented / built
   / tested / validated / committed) MUST be identifiable from the message.
3. MUST NOT claim in a commit message any check that was not run (§6.5).
4. One logical change per commit. A pipeline change and the generated
   output it produces belong in the same commit; unrelated module fixes
   MUST NOT be bundled into a regen commit.
5. Pure renames/moves MUST be separate from content edits in the same
   commit where practical, so the rename stays reviewable as `R100`.
6. Generated-output commits MUST name the regen command run (the
   `tools/regen_<module>.sh` invocation) in the body.
7. MUST NOT use placeholder subjects (`wip`, `fix stuff`, `updates`) on
   commits intended to land. Work-in-progress commits on a feature branch
   MUST still say what is incomplete.

## 11. Regen workflow

1. The pipeline order is fixed: `prepare_<module>.py` → 
   `patch_<module>_output.py` → `regen_<module>.sh`. MUST NOT skip the
   patch step or reorder steps.
2. Before running a regen, MUST check `git status` for the generated paths
   it will touch. Pre-existing dirty generated files MUST be reported, not
   silently overwritten and absorbed into your diff.
3. After a regen, MUST inspect `git diff --stat` on the generated paths.
   Unexpected churn (files changed that the task did not name) is a
   stop-and-report, not a commit.
4. If regen output differs from the committed output, exactly one of these
   is true: the pipeline changed, or the pipeline input changed. MUST
   identify which before committing; "regen produced a diff" is not a
   reason.
5. MUST NOT hand-edit generated output (§4.5). Fix `prepare_` or `patch_`
   and re-run.
6. A new module migration MUST create its `tools/` triplet first, then
   generate output through it. Generated output with no triplet is not a
   migration; it is untracked scratch (§3).
7. Pipeline scripts MUST be deterministic and idempotent: re-running a
   regen with unchanged input MUST produce no diff. A regen that always
   churns is a bug in the pipeline, to be reported as such.
8. MUST NOT run `tools/reproduce_all.sh` or a full-workspace regen to
   validate a single-module change (§6.3). Scope the regen to the module.

## 12. Harness parity reporting

1. `cpp/harness/run.sh` output is the parity evidence. Reports MUST quote
   the exact command and the pass/fail counts it printed, per module.
2. A module with a failing or unrun harness is NOT validated (§6.4),
   regardless of unit-test results. Report it as partial with the missing
   step named (§9.5).
3. MUST NOT edit harness expectations to match Rust output without
   evidence from the original C++ (`cpp/extracted/`). The C++ side is the
   reference; the harness exists to catch Rust divergence, not ratify it.
4. Harness results MUST be reported separately per variant (§9.4): base,
   `_td`, and `_w32` results are three results, not one.
5. If the harness cannot run (missing toolchain, missing asset, build
   failure in `cpp/harness/`), MUST state the exact blocker and the exact
   error line. MUST NOT claim parity from unit tests alone.
6. Harness fixes MUST land in `cpp/harness/` or the Rust crate, never by
   weakening the comparison (looser tolerance, skipped cases, deleted
   assertions) without documenting the C++ evidence for the change in the
   owning audit doc (§5.4).

## 13. Delegation, Fan-Out, Model Routing, Rate Limits, Review, Benchmarks, and Changelog

### 13.1 Delegation and fan-out
The orchestrator decomposes every task into independent lanes and fans work out to subagents. Subagents may fan their work out further using their own `tasks`. Batch independent lanes; sequence only genuine dependencies; never create duplicate lanes; preserve designer intent. No stubs, placeholders, TODOs, or silent scope narrowing.

### 13.2 Model routing
Worker subagents run `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b` or `nvidia/nvidia/nemotron-3.5-lightning-30b-a3b`. Advisors and small agents run `nvidia/thinkingmachines/inkling-2-mini` or `nvidia/thinkingmachines/inkling-2-small`.

### 13.3 Rate limits
Cap cumulative agents and API calls across all providers; in `~/.omp/agent/config.yml`, `task.maxConcurrency: 4` bounds concurrent task agents. Never exceed known provider rates. On 429, back off and serialize. `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b` is allowlisted in `perCallModelAllow` for task spawning.

### 13.4 Council/judge review
A councillor/reviewer/judge must review and critique work at the end of every task. The councillor, reviewer, verifier, auditor, and security-reviewer roles exist per the orchestration roster; use them before reporting done.

### 13.5 Benchmarks and traces
Do not rely on developers' advertised RAM figures. Benchmark total proportional memory (PSS) across all browser processes with identical pages, identical conditions, and extensions disabled. Benchmark and track traces and profile timings for every action function process and everything measurable. Keep all metrics, traces, and benchmarks in `BENCHMARKS.md` with dated history over time to track results, growth, or digression.

### 13.6 Code change discipline
Make code changes only when there is a specific need. Keep all existing code unless explicitly asked to do something different. For efficiency and speed, do not make changes without measurable speed benefits; roll back changes that do not. Make deliberate, specific changes; keep code optimized, organized, and clean. No bloat or unwanted comments unless specifically asked.

### 13.7 Changelog and versioning
Document all code changes in `CHANGELOG.md` using semantic versioning, with date-time stamps. Newest entry or version at the top; push older entries down on each update.

### 13.8 NEXT_TASK.md
NEXT_TASK.md is a priority to maintain. Keep it current as the single source of what to do next; update it as work completes and new work is identified.
