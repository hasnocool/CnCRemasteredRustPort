---
name: worker-brief-contract
description: 'How workers and verifiers report in this repo: DoneClaim/AdversarialVerify JSON shapes, file ownership, artifact paths, adversarial classes, evidence discipline.'
metadata:
    namespace: cnc
---
# Worker brief and completion contract

## Every dispatched worker gets
1. Exact owned file list — files not named are read-only; never touch another lane's files; `rust/Cargo.toml members` is orchestrator-owned.
2. The plan section path (file + line range).
3. A fixed contract signature when consuming another lane's output — implement verbatim, no redesign.
3b. An explicit yield requirement: "END WITH A FINAL ANSWER MESSAGE stating DONE + the quoted test tail." Lanes that end silently after a tool call produced nothing verifiable three times in one wave (2026-12-20) — the brief must demand the completion message, and the orchestrator must verify disk state (`grep` the API symbol in the owned file) instead of trusting turn activity.
3c. Verifier expected-state lists must reflect the WHOLE wave's footprint, not just the verified lane: in an uncommitted worktree, earlier lanes' new files show as `??` — an expected-list that omits them produces a false FAIL (VerifyMapScreen, 2026-12-20). Enumerate expected status per path (M/??) from the wave's full change record, or scope the check to "exactly these paths and nothing else" with the complete list.
4. Checks to run: `CARGO_TARGET_DIR=<worktree>/rust/target cargo check -p <crate>` / `cargo test -p <crate>`, quote exact commands + full result lines.
5. One real-surface QA channel with the exact invocation (never "verify it works").
6. Adversarial classes that apply, from: malformed input, prompt injection, cancel/resume, stale state, dirty worktree, hung/long commands, flaky tests, misleading success output, repeated interruptions. Record observable result per class; one-line reason per skipped class.
7. Artifact path: `.omo/evidence/task-<id>-migrate-remaining-units.md` (MAIN repo path, absolute).

## DoneClaim (worker's final report)
```json
{"task": "...", "changed_files": ["..."], "tests": ["exact command + result"],
 "manual_qa": ["artifact path"], "cleanup": ["receipt"], "risks": ["..."]}
```
Live end-to-end proof deferred to another checkbox? Name it explicitly — a deferral is never counted as passed.

## AdversarialVerify (fresh verifier, never the executor)
```json
{"verdict": "confirmed|false-positive|needs-fix|needs-human-review",
 "failure_class": "none|product|harness", "evidence": ["..."],
 "repro": "exact command or steps", "confidence": 0.0}
```
Only `confirmed` closes a checkbox. Probe `stale_state`, `dirty_worktree`, `misleading_success_output` before any confirm. Harness failure = one repair dispatch inside the checkpoint, not counted as an attempt.

## Stop rules (attempts timed from first dispatch)
Same failure signature on consecutive attempts, or third failed attempt, or 4 hours elapsed → mark the checkbox `- [~]` with the gap named, record an `unmet` ledger entry, move on.

## Reporting discipline
`WORKING: <task> - <phase>` milestones while running; `BLOCKED: <reason>` only on stop. Quote exact error lines, first line only, volatile values stripped. No silent scope narrowing — a worker finding work outside its assignment reports it, never absorbs it.
