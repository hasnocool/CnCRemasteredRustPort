---
name: model-routing
description: 'Subagent model routing and Agnes 429 rate-limit discipline in this harness: agnes-3.0-flash is the primary lane model (user directive 2026-12-19), inkling-2-small only a config fallback; tier behavior, backoff, mailbox resume.'
metadata:
    namespace: cnc
---
# Model routing and rate-limit discipline

## Routing facts
- Spawned fixer/verifier lanes route to `agnes/agnes-3.0-flash:{medium|minimal}`; effort `lo` → minimal tier, `med`/`hi` → medium tier. `inkling-2-small` is the config-listed fallback name, not what actually runs.
- User directive (2026-12-19): prefer agnes-3.0-flash for all subagents.

## 429 behavior (observed 2026-12-19)
- Medium tier saturates first; minimal tier survives longer but is NOT immune — it dies too once the window is dry.
- A 429 kill is a HARNESS failure: it never counts against a checkbox's attempt budget. Record `failure_class: harness` in the ledger; one repair dispatch per recurrence window.
- A lane killed mid-run may have PARTIAL EDITS on disk — always `git status` + `git diff` its owned paths before resuming; continue from the diff, never redo, never revert (see session-bootstrap).

## Discipline
1. Never respawn-spam. Stagger resumes: one lane at a time into a dry window; a single 54s run can squeeze through where parallel bursts all fail.
2. Backoff timer pattern: `sleep 900 && echo wake-marker` as a background job (timeout 960) — its completion wakes the orchestrator without polling. Corridor the next resume attempt to the wake.
3. Resume a parked lane via `write agent://<id>` with: state correction (what is on disk), assignment reminder, artifact path. Keep the message self-contained — the lane lost its working context.
4. Downshift strategy when a tier is dry: re-cut medium-effort work into separate low-effort lanes with surgical briefs (exact vendor file:line pointers, exact commands, exact artifact paths). Split per crate when the work is twin-shaped (base vs `_td`), keeping API names mirrored between lanes — state the mirror list explicitly in both briefs.
5. Verify-lane verdicts still owed after a 429 death get re-queued behind implementation resumes; never verify two lanes simultaneously in a dry window.
6. Quota-window shape (2026-12-20): once exhausted, the limit becomes **1 request per 5 minutes** — parallel lanes STARVE each other for the single slot (both die while interleaving). Topology switch: ONE lane at a time until the window resets; hold the other lane's resume until the active one lands.
7. Timer-wake pattern for windows: `sleep 360 && echo marker` as a background job wakes the orchestrator without polling; fire resume attempts only AFTER the retry-after timestamp passes, not inside the same dry window (a resume itself burns the slot).
8. Silent-end failure mode: a lane can end after a tool result WITHOUT answering or yielding — repeatedly, while producing ZERO disk changes. Diagnosis: `grep -c "<api-symbol>" <owned file>` (0 = work never landed despite turns of "progress"). A lane with 2+ silent ends is poisoned — kill it via `write proc://<id>/kill` (empty content) and respawn FRESH with a tighter brief: paste API signatures/line ranges directly, state "you MUST end with a final answer message", scope to one edit + one test + one artifact.
9. Escape hatch: spawn via the eval kernel (`h = agent(prompt, agent="fixer", label=...)` then `await h.wait()`) — different spawn runtime for the same roster agents when the task-tool lane keeps dying. Still agnes-backed, so tier discipline still applies.
10. Stale mailboxes keep firing queued resume messages even after a kill request — verify death via `agent://<id>` (expect idle/cancelled) and expect ONE more drain notice; do not re-message a poisoned lane.
11. Task shape decides tier survival (observed 2026-12-20): crate-extension and mechanical apply-succeed on minimal tier; INTEGRATION-shaped tasks (multi-file context + judgment over another lane's API) died 4/4 with silent ends. Escalation ladder that works: oracle at high effort (different model backend, read-only) produces a decision-complete edit spec incl. exact code + test body, then a lo-tier fixer applies it as a mechanical diff. Routing rule: >2 files of context or any judgment over an unfamiliar API = spec-first, never direct-dispatch.
