---
name: cnc-1to1-review
description: >-
  Runbook for high-accuracy 1:1 C++/Rust migration reviews in CnCRemasteredRustMigration:
  auditing original EA C++ vs extracted C++ vs Rust crates, building and debugging both
  sides with cargo/clang++, verifying 1:1 differential harness parity, and posting
  evidence-backed PR reviews via gh.
---

# CnC 1:1 Migration Review Runbook

Use this skill when reviewing migrated crates, debugging C++/Rust output mismatches, verifying 1:1 parity, or submitting GitHub PR reviews with `gh` in `CnCRemasteredRustMigration`.

For workspace-wide shape audits, module-pair censuses, RA vs TD vs `_w32` comparisons, and batch shape audits across C++/C#/Rust, use the sibling skill `cnc-shape-audit` instead; this skill remains the per-module/PR review runbook.

## 1. Module Naming & Original C++ Mapping

- **Red Alert (`cnc_<mod>`)**:
  - Rust crate: `rust/cnc_<mod>/` (`src/lib.rs`, `src/generated.rs`, optional `src/abi.rs`, `tests/parity.rs`)
  - Extracted C++: `cpp/extracted/<mod>/`
  - Original EA C++: `CnC_Remastered_Collection/REDALERT/<MOD>.CPP` and `<MOD>.H`
  - Regen & patch tools: `tools/regen_<mod>.sh`, `tools/prepare_<mod>.py`, `tools/patch_<mod>_output.py`
  - Differential harness: `cpp/harness/<mod>_diff.cpp`
- **Tiberian Dawn (`cnc_<mod>_td`)**:
  - Rust crate: `rust/cnc_<mod>_td/`
  - Extracted C++: `cpp/extracted/<mod>_td/`
  - Original EA C++: `CnC_Remastered_Collection/TIBERIANDAWN/<MOD>.CPP` and `<MOD>.H`
  - Differential harness: `cpp/harness/<mod>_td_diff.cpp`

> Always pass `--manifest-path rust/Cargo.toml` to `cargo`. Do not rely on the scratch root `Cargo.toml`.

## 2. Per-Module Build, Test & Parity Verification

Replace `<crate>` (e.g. `cnc_teamtype`) and `<mod>` (e.g. `teamtype`) for each module in scope:

```bash
# 1. Format, check, unit/parity tests (both debug and release), clippy, staticlib
cargo fmt --manifest-path rust/Cargo.toml --all -- --check
cargo check --manifest-path rust/Cargo.toml -p <crate> --all-targets
cargo test --manifest-path rust/Cargo.toml -p <crate> --tests
cargo test --manifest-path rust/Cargo.toml --release -p <crate> --tests
cargo clippy --manifest-path rust/Cargo.toml -p <crate> --all-targets -- -D warnings
cargo build --manifest-path rust/Cargo.toml --release -p <crate>
```

### Verify `generated.rs` Reproducibility (when `cpp2rust` is present)

Regen also overwrites extracted C++: the regen script runs the prepare script, which rewrites cpp/extracted sources in place. Restoring generated.rs alone does not recover those edits.
Run regen in an isolated copy or worktree containing the changes under review, never in a checkout with uncommitted edits to lose. If in-place is unavoidable, snapshot the extracted directory alongside generated.rs and restore both afterwards.

```bash
cp rust/<crate>/src/generated.rs /tmp/orig_generated.rs
bash tools/regen_<mod>.sh
diff -u /tmp/orig_generated.rs rust/<crate>/src/generated.rs
cp /tmp/orig_generated.rs rust/<crate>/src/generated.rs
```

### Build & Run the C++ Differential Harness

Find the exact `clang++` command for `<mod>` in `cpp/harness/run.sh`:

```bash
rg -n "<mod>_diff" cpp/harness/run.sh -A 5 -B 2
```

First run any preparation commands in run.sh immediately preceding the module compile (e.g. prepare_hsv_reference.sh creates /tmp/patched_hsv.cpp). Then run the exact clang++ command and execute the binary, confirming 0 failures.

### Full Workspace CI Gate

```bash
bash scripts/ci-local.sh          # mandatory fmt/check/test/release/clippy gate
bash scripts/ci-local.sh --full   # also runs release tests, tools/reproduce_all.sh, cpp/harness/run.sh
```

## 3. Debugging C++/Rust Output Mismatches

When a differential harness fails or crashes:

1. Build the Rust debug staticlib:
   ```bash
   cargo build --manifest-path rust/Cargo.toml -p <crate>
   ```
2. Compile the C++ harness with debug symbols and sanitizers to `/tmp/cnc_<mod>_dbg` (using the exact `-I`, `-isystem`, `-D`, and `.cpp` list from `cpp/harness/run.sh`, replacing `-O2` with `-g -O0 -fsanitize=address,undefined -fno-omit-frame-pointer` and linking `rust/target/debug/libcnc_<mod>.a` or `release/libcnc_<mod>.a`):
   ```bash
   /tmp/cnc_<mod>_dbg
   ```
3. Compare debug vs release behavior to check for optimizer-triggered UB.
4. Trace divergences back across the 5 layers:
   - `CnC_Remastered_Collection/{REDALERT,TIBERIANDAWN}/` (authoritative C++ truth)
   - `tools/prepare_<mod>.py` & `cpp/extracted/<mod>/` (Win32/`long`/stubbing assumptions)
   - `tools/normalize_cpp2rust.py` & `tools/patch_<mod>_output.py`
   - `rust/<crate>/src/generated.rs` & `rust/<crate>/src/lib.rs` (C ABI, pointer lifetimes, globals)
   - `cpp/harness/<mod>_diff.cpp` (harness reset/snapshot logic)

## 4. 1:1 Port Review Checklist

Verify every item before approving:
- [ ] Crate is declared in `rust/Cargo.toml` `members` (no orphan disk crate).
- [ ] All non-excluded functions, constants, enums, globals, and struct layouts match the original C++ 1:1.
- [ ] Any excluded sections (e.g. `CHEAT_KEYS`, `SCENARIO_EDITOR`) or unavoidable adaptations are explicitly justified, minimal, and documented.
- [ ] No Win32 `long` (32-bit) vs Linux `long` (64-bit), `c_char` signedness, bitfield, or wrapping-arithmetic mismatches.
- [ ] No dangling pointers on free/delete, unchecked raw-pointer dereferences in safe `extern "C"` functions, or `CString::new().unwrap()` panics across FFI.
- [ ] `rust/<crate>/tests/` exists, resets/serializes shared globals (`Mutex`), and tests edge cases in both debug and release.
- [ ] `cpp/harness/<mod>_diff.cpp` is wired into `cpp/harness/run.sh` and passes with `0 failures`.

## 5. Reviewing & Commenting via GitHub CLI (`gh`)

Determine `<OWNER/REPO>` from `git remote -v` (e.g. `hasnocool/CnCRemasteredRustPort`), and always pass `-R <OWNER/REPO>`.
If running inside a restricted sandbox blocks network or `~/.config/gh` auth, retry only the `gh` command itself with `BypassSandbox: true` (never elevate builds/tests). If `gh` is still unauthenticated on the host, stop and ask the user to run `gh auth login`.

```bash
# Inspect PR
gh pr view <PR> -R <OWNER/REPO>
gh pr diff <PR> -R <OWNER/REPO>
gh pr checks <PR> -R <OWNER/REPO>

# Submit review from a prepared body file (never pipe gh output unnecessarily)
gh pr review <PR> -R <OWNER/REPO> --comment --body-file /tmp/gh_review_<PR>.md
gh pr review <PR> -R <OWNER/REPO> --request-changes --body-file /tmp/gh_review_<PR>.md
gh pr review <PR> -R <OWNER/REPO> --approve --body-file /tmp/gh_review_<PR>.md
```

Every GitHub review comment must cite:
1. Exact verdict and scope of checks actually run (Rust debug/release/clippy + C++ differential harness check counts).
2. Exact `file:line` references for each finding.
3. Original C++ vs Rust discrepancy and observed reproduction output.
