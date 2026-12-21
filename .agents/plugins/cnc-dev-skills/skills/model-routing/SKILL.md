---
name: model-routing
description: 'Subagent model routing and rate-limit discipline for this harness: observed working models, tier mapping, 429 discipline.'
metadata:
    namespace: cnc
---
# Model routing and rate-limit discipline

## Routing facts
- Spawned fixer/verifier lanes route to `inkling-2-mini:{low,medium,high}` — these three model strings are the only ones observed to land and complete work in this harness (2026-12-20). `inkling-2-small` is a config fallback name only; actual routing resolves to the three strings above per effort tier.
- Tier mapping: `effort lo` → `inkling-2-mini:low`, `med` → `inkling-2-mini:medium`, `hi` → `inkling-2-mini:high`. Each tier draws from a separate pool; cycling through them avoids exhausting a single tier's quota.
- Never use `zai/glm-5.3` (EOL 2026-10-28, HTTP 410), `prime-intellect/intellect-4:free` (429-dry), `meta/muse-glimmer-30b` (EOL 2026-11-24, HTTP 410), or `openrouter/prime-intellect/intellect-4:free:low` (429-dry). These providers are permanently unavailable or rate-limited and will kill any lane that lands on them.
- If a lane dies with a 429 or cooling message, record `failure_class: harness` in the ledger; it never counts against a checkbox's attempt budget.
- NVIDIA model rate limiting (2026-12-20): the NVIDIA model pools (`nvidia/*`) are currently rate-limited beyond the harness's retry budget; observed patterns include 429 after ~1–2 requests and `smart-rotation all accounts cooling` after 3–5 requests. Do NOT spawn NVIDIA-model lanes; if a lane lands on one, it will die with a 429/cooling death. Should NVIDIA pools recover, the discipline should add a per-request backoff of `retry-after` seconds + 60s buffer, and cycle through `nvidia/*` models using the same effort-tier mapping. Until then, treat any NVIDIA model string as a health signal to kill and respawn FRESH into an `inkling-2-mini` pool.

## Discipline
1. **Never respawn-spam.** Stagger resumes: one lane at a time into a dry window; a single 54s run can squeeze through where parallel bursts all fail.
2. **Backoff timer pattern:** `sleep 900 && echo wake-marker` as a background job (timeout 960) — its completion wakes the orchestrator without polling. Corridor the next resume attempt to the wake.
3. **Resume a parked lane** via `write agent://<id>` with: state correction (what is on disk), assignment reminder, artifact path. Keep the message self-contained — the lane lost its working context.
4. **Downshift strategy** when a tier is dry: re-cut medium-effort work into separate low-effort lanes with surgical briefs (exact vendor file:line pointers, exact commands, exact artifact paths). Split per crate when the work is twin-shaped (base vs `_td`), keeping API names mirrored between lanes.
5. **Verify-lane verdicts** still owed after a 429 death get re-queued behind implementation resumes; never verify two lanes simultaneously in a dry window.
6. **Quota-window shape:** once exhausted, the limit becomes **1 request per 5 minutes** — parallel lanes STARVE each other for the single slot (both die while interleaving). Topology switch: ONE lane at a time until the window resets; hold the other lane's resume until the active one lands.
7. **Timer-wake pattern for windows:** `sleep 360 && echo marker` as a background job wakes the orchestrator without polling; fire resume attempts only AFTER the retry-after timestamp passes, not inside the same dry window (a resume itself burns the slot).
8. **Silent-end failure mode:** a lane can end after a tool result WITHOUT answering or yielding — repeatedly, while producing ZERO disk changes. Diagnosis: `grep -c "<api-symbol>" <owned file>` (0 = work never landed despite turns of "progress"). A lane with 2+ silent ends is poisoned — kill it via `write proc://<id>/kill` (empty content) and respawn FRESH with a tighter brief: paste API signatures/line ranges directly, state "you MUST end with a final answer message", scope to one edit + one test + one artifact.
9. **Escape hatch:** spawn via the eval kernel (`h = agent(prompt, agent="fixer", label=...)` then `await h.wait()`) — different spawn runtime for the same roster agents when the task-tool lane keeps dying. Still agnes-backed, so tier discipline still applies.
10. **Stale mailboxes** keep firing queued resume messages even after a kill request — verify death via `agent://<id>` (expect idle/cancelled) and expect ONE more drain notice; do not re-message a poisoned lane.
11. **Task shape decides tier survival** (observed 2026-12-20): crate-extension and mechanical apply-succeed on minimal tier; INTEGRATION-shaped tasks (multi-file context + judgment over another lane's API) died 4/4 with silent ends. Escalation ladder that works: oracle at high effort (different model backend, read-only) produces a decision-complete edit spec incl. exact code + test body, then a lo-tier fixer applies it as a mechanical diff. Routing rule: >2 files of context or any judgment over an unfamiliar API = spec-first, never direct-dispatch.
