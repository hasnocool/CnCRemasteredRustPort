# CnC 1:1 Migration Reviewer Plugin

Workspace Antigravity plugin providing a specialized high-accuracy reviewer agent and runbook skill for `CnCRemasteredRustMigration`.

## Included Components

- **Agent** (`agents/cnc-migration-reviewer.md`): Registered as both a subagent (`subagent: true`) and selectable primary agent (`mainAgent: true`). Audits 1:1 fidelity against `CnC_Remastered_Collection/`, builds and debugs C++ differential harnesses and Rust debug/release crates, verifies 1:1 outputs, and submits reviews/comments via `gh`.
- **Skill** (`skills/cnc-1to1-review/SKILL.md`): Step-by-step commands for per-module Rust/C++ builds, `regen_*.sh` reproducibility checks, ASan/UBSan debugging, 1:1 fidelity auditing, and `gh` PR review submission.
- **Skill** (`skills/cnc-shape-audit/SKILL.md`): Workspace-wide/batch shape audit runbook — fresh census, RA/TD/`_w32` pair comparison, C# (`CnCTDRAMapEditor`) audit-only reference, classification/severity taxonomy, and prioritized 1:1 recommendations. Routing: shape/census/batch audit -> `cnc-shape-audit`; per-module PR review -> `cnc-1to1-review`.

## Usage

- **Primary agent**: Select **cnc-migration-reviewer** in the Antigravity agent selector (or `agy --agent cnc-migration-reviewer` / `/agents` in CLI).
- **Subagent delegation**: Ask the main agent to delegate a PR or module review to `cnc-migration-reviewer`.
- **Prerequisites**:
  - `cargo`, `rustc`, `clang++`, `python3`, `git` in `PATH`.
  - `cpp2rust` (`/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust` or `CPP2RUST`) for `regen_*.sh` checks.
  - `gh` authenticated (`gh auth status`) for reading PRs and posting GitHub review comments.
