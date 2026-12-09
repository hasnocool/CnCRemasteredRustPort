# migrate-remaining-units - Work Plan

## TL;DR (For humans)

**Who this is for and what changes for them:** Anyone who has to trust this repository
- a worker executing the migration, a reviewer checking it, and whoever decides whether
the whole thing is achievable. Today nobody can trust a number in the docs, because
eleven different counts disagree across three files and the queue starts with a unit
that measurement says is one of the hardest. After this plan, every number is checked
by a command that fails when it drifts, the queue is ordered by what things actually
cost, and the boundary between "migratable" and "needs the object model" is written
down with the evidence instead of guessed at.

**What you'll get:** 36 tasks across six waves. First the honesty fixes - one generator
that owns every count, a defined denominator, the eleven contradictions reconciled
(defined once, in todo 4), and a stray file removed from the shipped source tree, plus
the migration tree's version-control decision settled (todo 36). Then twenty-three more modules
migrated the way the existing fifty-seven were, each with both a Rust translation and
a side-by-side test against the original C++ code. Finally, a written answer to the
question this repo has never answered: which of the remaining units can actually be
done, and which cannot, and why.

**Why this approach:** The recipe that has already worked fifty-seven times is
documented and repeatable - extract, translate, patch, wrap, then prove it against the
original. This plan does not invent a new method; it applies the proven one to the
units it was proven on, and spends its one genuine open question (whether an upstream
compiler change could remove the need for a workaround in the middle band of the
object-model wall) on a cheap experiment rather than an assumption.

**What it will NOT do:** It will not touch the shipped Electronic Arts source tree
except to delete one stray probe file that was never part of it. It will not attempt
the units that read and write the C++ virtual-method tables by hand - those are
impossible to translate faithfully and the plan says so with the measurement rather
than quietly leaving them out. And it will not declare a subset of the work "done":
every task either lands with its evidence or records a rejection with its counts.

**Effort:** XL

**Risk:** High - the last wave's answer is not known in advance, and **twenty-three**
module migrations each carry the translator's undocumented rough edges.

**Decisions to sanity-check:** the published denominator (there are three defensible
ones and this plan picks one and defines it), the queue order (measured cost rather
than file size), and whether the experiment in the final wave should be its own plan
rather than buried in this one.

---

> TL;DR (machine): XL effort, High risk; 36 tasks / 6 waves, 23 module migrations plus the honesty infrastructure and a measured object-model boundary; every count generated or asserted, both halves of evidence per module, all five contracts green.

## Scope
### Affected user and ideal state

**Affected users, in the order this plan must serve them:**

1. **The worker session** executing this plan - it has zero interview context, so every
   todo names every path, every assert, every command and every evidence location.
2. **The reviewer** - accepts only verifiable evidence; every todo ends in an artifact a
   command can be pointed at.
3. **A future maintainer** reading `README.md` / `docs/hybrid-migration.md` / `TODO.md`
   to know what is done, what is left, and what the walls cost. Today those files
   contradict each other in eleven places, so no number in them can be trusted.
4. **Whoever decides whether this migration is achievable** - needs the
   migratable/object-model boundary stated with the measurement, not "58 of 428,
   nobody knows what the rest cost."

| Row | Statement | Reason |
| --- | --- | --- |
| IS-1 | A worker session can execute any todo cold: exact paths, commands, asserts and evidence paths, zero judgment calls | the executor has no interview context; an unmade choice is a choice made differently twice |
| IS-2 | Every migrated module carries **both** halves of the evidence - a C++ differential harness and Rust-side tests - and all five contracts are green | `docs/hybrid-migration.md:2732-2737`; two crates once shipped with a harness and no tests and were caught by an audit, not a test |
| IS-3 | Every expectation in every new test is **read off the shipped function, not guessed**; where a first reading disagreed, the measured answer is pinned | `cnc_face` ("Three of my own expectations were wrong", `docs/hybrid-migration.md:2245`) and `cnc_door` ("Several of my own expectations were wrong", `:2343`) carry that record; `coord` and `fly` do not, and this plan must not claim they do. A guessed expectation is an uncaught wrong one |
| IS-4 | The repo has ONE source of truth for every count, and each doc number is either generated from it or asserted against it by a command that fails on drift | the eleven contradictions (the drift inventory's ten rows A-J plus the TODO cross-reference, decomposed in todo 4); a number no command checks rots |
| IS-5 | The denominator is stated with its definition, so "N of M" means the same thing in every file | 428 vs 494 vs 57-vs-58 are three different M's in use |
| IS-6 | The queue is ordered by **measured** cost, not by how small a unit looks | `turret` is 10 live statements on a 3,541-line umbrella-stripped closure with 38 virtual declarations in `FOOT.H`. (The earlier 16-class claim traced to a draft enumeration that lists 15 names and no protocol reproduces it; the class count now comes from todo 2 class-set output rather than being asserted) |
| IS-7 | The boundary of what the hybrid route can do is stated with the measurement that establishes it, and the plan does not pretend past it | Of the 277 live `function.h`-bucket units (classifier, disk-verified), the draft's preprocessor audit measured 242 reaching at least one `*Class` and 35 reaching none; 348 top-level units carry the include syntactically and 320 of them are live -- todo 2's measurement settles the final split, and these figures carry no checked-in artifact until it does |
| IS-8 | The vendor tree is never edited, and no plan artifact dirties it | `REDALERT/ft.cpp` is a leftover probe; a plan that edits the vendor tree makes the harness self-referential |
| IS-9 | Every new regen script is covered by the reproduce contract's coverage assertion | the `regen_lzo1x.sh` hole: 2 of 57 modules sat outside the contract for as long as it existed (note: `covered` counts files left byte-identical, so the no-regen-script case is caught by `tools/gen_todo.py`'s per-crate regen assertion, not by `reproduce_all.sh`'s uncovered check) |
| IS-10 | The two open measurement questions (the `WIN32` build symbol, the measurement flag set) are settled before any unit is planned against either answer | five Red Alert units move across the compiled-out/live boundary on the `WIN32` answer |

| Row | Difference between that row and today | Why it matters |
| --- | --- | --- |
| GAP-1 | No decision-complete plan exists for the remaining work | this request |
| GAP-2 | Eleven places in the docs assert different numbers for the same thing | IS-4 unmet; see the drift inventory below |
| GAP-3 | The denominator "428" is asserted without a definition and is 67 units short of the disk (66 after todo 7 deletes `REDALERT/ft.cpp`) | IS-5 unmet |
| GAP-4 | `TODO.md`'s queue leads with `turret`, which is band 3, and mis-states `stats`' and `turret`'s walls | IS-6 unmet; measured |
| GAP-5 | 19 units are unmigrated with no queue, order or cost. The "19" reconciles as **9 twins + 5 new-kind (the two `RAND`s among them) + 5 recorded-disposition units that still carry live lines = 19**; the 9 gated no-class units (todos 24-32) are an additional, separately-classified set whose queue position is conditional on todo 33 | IS-2/IS-3 unmet for them |
| GAP-6 | The unit-object-model wall (242 of 277 live `function.h`-bucket units reaching a class, by the measurement above, provisional until todo 2) has no stated route or boundary | IS-7 unmet |
| GAP-7 | `REDALERT/ft.cpp` (a stray probe), `coord.o`/`door.o`/`fly.o` (compile probes, not gitignored) dirty the tree | IS-8 unmet |
| GAP-8 | `tools/gen_todo.py` asserts only coverage, not the counts | IS-4 unmet |
| GAP-9 | The measurement protocol is not a repo tool, so the wall's numbers cannot be re-derived | IS-10 unmet |
| GAP-10 | `WIN32` is unsettled, moving five units across buckets | IS-10 unmet |

### Must have

* **C0 - the measurement gate, first.** Settle `WIN32` from the shipped
  `PreprocessorDefinitions`; land the measurement protocol as a repo tool; publish the
  denominator with its definition. Nothing else is planned until these land.
* **C3 - the honesty infrastructure.** One generated source of truth;
  `tools/gen_todo.py` extended to assert every count; the eleven contradictions
  reconciled; the stray probe and artifacts deleted and gitignored.
* **C1 Tier 1 - the nine TD twins** whose recipe already exists (`coord`, `door`,
  `facing`, `flasher`, `fly`, `fuse`, `ini`, `mixfile` RA->TD; `ipx95` TD->RA).
* **C1 Tier 2 - the measured new kinds**: `lzwotraw` (K4, **three shipped defects** --
  the shipped source does not compile and the compiler names all three, one more than
  the disposition row records), `rand` RA+TD (K5, six portable MASM instructions),
  `getcpu` (a wall the classifier's buckets never counted: its closure is four MASM
  symbols, all four defined in `.ASM`), and `cominit` (COM, both paths).
  **`mpu` is deliberately NOT in this list**: the audit measured its only function,
  `Get_CPU_Clock`, as inline assembly (`db 0fh,031h`) under a `__BORLANDC__` guard that
  is never defined - so there is no live code to migrate, and it belongs in the
  measured-disposition bucket alongside the compiled-out units, not in a migration
  queue. It is recorded here so its omission is a decision, not an oversight.
* **C1 Tier 3 - the nine unclaimed no-class units**, each gated by its own measurement
  todo that can reject it: `2KEYFRAM` (RA), `KEYFRAME` (TD), `CONST`, `PROFILE` (TD),
  `WOL_GSUP`, `WOLSTRNG`, `ADPCM`, and both `IPX` copies. Both `RAND` copies sit in
  Tier 2 because their wall (the six-instruction MASM) is a *kind* this repo has
  already solved, not an unmeasured one.
* **C2 - the object-model boundary.** Size band 2 (the three-times-proven
  stub/de-virtualise route) with the cheap PR-#348 experiment, then either route it or
  state it unreachable.
* Both halves of evidence per module; five contracts green after every module.

### Must NOT have

* **Any edit to `CnC_Remastered_Collection/`.** The vendor tree is the reference. The
  sole exception is deleting the stray `REDALERT/ft.cpp`, which is not a shipped unit.
* **No planning for the 58 `WIN32LIB` units** - a Windows vendor library the repo does
  not have. Recorded, not attempted.
* **No attempt at band 3** - `turret`, `stats`, `tracker`, `ABSTRACT.CPP`, and the
  `FootClass`/`TechnoClass` core. The plan states the boundary; it does not cross it.
* **No migration of the measured-but-unqueued no-class units.** Each is recorded below
  with its measured count and reason, so a maintainer finds them neither migrated nor
  unaccounted for - the failure mode the review named as a blocker. This is a
  *recorded disposition*, not a silent omission:

  | unit | measured own live lines | reason it is queued nowhere |
  | --- | --- | --- |
  | `rawolapi` | 0 | whole body inside `#ifdef WOLAPI_INTEGRATION` (`RAWOLAPI.CPP:16-2099`) |
  | `wol_main` | 0 | same guard (`WOL_MAIN.CPP:16-284`) |
  | `mcimovie` | 0 | whole body inside `#ifdef MCIMPEG` (`MCIMOVIE.CPP:18,33`; never defined - only the commented `//#define MCIMPEG` at `REDALERT/DEFINES.H:133`) |
  | `mci` | 0 | whole body inside `#ifdef MCIMPEG` (`MCI.CPP:18,33`; never defined) |
  | `alloc` (TD) | 0 | whole body inside `#if (0)` (`TIBERIANDAWN/ALLOC.CPP:40`) |
  | `mpu` | 0 | its only function sits behind a never-defined `__BORLANDC__` guard |
  | `mplib` | 75 | reaches `<i86.h>`/`magic.h`/`rtq.h` - DOS DPMI, absent here; expands to ~603/~593 preprocessor lines and carries 2 compile errors |
  | `w95trace` | 55 | reaches `::OutputDebugStringW` - Windows; expands to ~408 preprocessor lines |
  | `int` | 4 | already inside the `pk`/`ini`/`mixfile` closures (`docs/hybrid-migration.md:2517`); expands to ~1,337 preprocessor lines |
  | `stub` | 4 | a `main()`: no code to migrate; expands to ~1,163 preprocessor lines |
  | `_wsproto` | ~3 | a declaration |

  `int`, `stub` and `_wsproto` need no measurement todo - the reason is already measured
  and recorded.

  **The second table: the eight units the exploration evidence names that no wave of
  this plan migrates.** The review's round-2 blocker - the plan's own words were "a
  maintainer finds them neither migrated nor unaccounted for - the failure mode the
  review named as a blocker", and eight units were in exactly that state:

  | unit | measured state | disposition |
  | --- | --- | --- |
  | `KEY.CPP` | classifier `ok (needs header closure)`; reaches `WWKeyboardClass`; no crate | band 2/3, not a Tier-3 no-class unit -- the Windows-keyboard wall |
  | `KEYBOARD.CPP` | `ok (needs header closure)`; reaches `WWKeyboardClass` | the same wall |
  | `MPMGRD.CPP` | `ok (needs header closure)`; reaches `MPlayerManClass`/`ConnManClass`, includes `mplib.h`/`rtq.h` | the DOS-DPMI wall already recorded for `mplib` |
  | `SPRITE.CPP` | `ok (needs header closure)`; reaches `BitmapClass`/`GraphicBufferClass`, includes `<wwlib32.h>` | the Windows-vendor-library wall already recorded for the 58 `WIN32LIB` units |
  | `CCDDE.CPP` (RA) | classifier COMPILED OUT; expands to 972 preprocessor lines under the shipped defines; own live lines unmeasured (preprocessing stops at `win32lib/timer.h:45`, `windowsx.h` not found - one of the 14 stub headers) | queued only on todo 1's `WIN32` verdict; recorded compiled-out under reading (a), measured live under reading (b) |
  | `DDE.CPP` (RA) | COMPILED OUT; expands to 472 preprocessor lines under the shipped defines (83 own live lines, provisional) | the same, on todo 1 |
  | `INTERNET.CPP` (RA) | COMPILED OUT; expands to 338 preprocessor lines under the shipped defines (198 own live lines, provisional) | the same, on todo 1 |
  | `TCPIP.CPP` (RA) | COMPILED OUT; expands to 456 preprocessor lines under the shipped defines (382 own live lines, provisional) | the same, on todo 1 |

  (`stats` is the fifth of todo 1's contested five and *is* dispositioned, in band 3
  at todo 35; `XPIPE.CPP` is genuinely accounted, migrated inside
  `cpp/extracted/xstraw/` as `cnc_xstraw`.)

  The four `WIN32`-contested units (`CCDDE`, `DDE`, `INTERNET`, `TCPIP`) are measured
  and dispositioned by todo 1; the four wall units (`KEY`, `KEYBOARD`, `MPMGRD`,
  `SPRITE`) are band-2/3, and their dispositions stand as recorded above - this plan
  does not re-measure them. The counts above are provisional in exactly the way the
  recipe's step 1 states: todo 1's `tools/measure_units.py` run is authoritative for
  the four contested units.
* **No reduced subset framed as the goal.** No todo is dropped for being large; no
  milestone is declared done while a tier is unmeasured.
* **No hand-written counts in the docs.** Every number is generated or asserted.
* **No normaliser change** unless unavoidable - and then it forces a
  full-regeneration pass with `tools/reproduce_all.sh` failing until every checked-in
  file is regenerated.
* **No edit to the checked-in `generated.rs` files by hand** - the regen scripts own
  them; `tools/reproduce_all.sh` is the arbiter.
* **No count of preprocessor lines as a unit's live lines** - six of the 44
  "compiled out" units expand to 12,342-17,242 lines of umbrella text while
  contributing zero of their own - measured as **12,501-17,373** non-blank lines, not
  the 12,342-17,242 an earlier draft quoted (the six are RA `INIBIN.CPP` and
  `CREW.CPP` at 17,373 non-blank / 17,431 total; TD `NULLMGR.CPP` 12,706, `NULLCONN.CPP` 12,684,
  `SEQCONN.CPP` 12,501 and `CREW.CPP` 12,501).

## Verification strategy
> Zero human intervention - all verification is agent-executable.
- Test decision: **tests-after, per module, with the differential harness as the
  primary oracle.** A module is not done until both halves exist. Rust tests are
  written *after* the translation is read, because the whole point is that their
  expectations are read off the shipped function - a TDD expectation would be a guess
  (IS-3).
- Framework: `cargo test` (both profiles, whole workspace) plus each module's
  `cpp/harness/<m>_diff.cpp` suite.
- Evidence: `.omo/evidence/task-<N>-migrate-remaining-units.<ext>`
- **The five contracts, run after every module that adds one.** Every command is
  root-anchored and none chains a `cd`, because the naive spelling - `cd rust && cargo
  build` then `tools/reproduce_all.sh` - dies at line 2 with exit 127 (there is no
  `rust/tools`) and line 5 with `cd: rust: No such file or directory`; run it verbatim
  and the two mandatory `cargo test` profiles - the ones that catch optimiser-only bugs
  - are the lines that vanish. Run each line verbatim from the repository root:
  ```bash
  cargo build --release --manifest-path rust/Cargo.toml --quiet   # exit 0
  tools/reproduce_all.sh                # "checked-in translations: N, covered: N",
                                       # 0 in "differs:", 0 in "failed:" (the exact lines
                                       # the script prints -- see note in the contract block)
  cargo test --release --workspace --tests --manifest-path rust/Cargo.toml   # 0 FAILED
  cargo test --workspace --tests --manifest-path rust/Cargo.toml            # 0 FAILED
  cpp/harness/run.sh                    # exit 0, zero "FAILURES:" lines
  ```
  Both profiles are mandatory: `docs/hybrid-migration.md:1226-1227` records that a bug
  only the optimiser has is invisible otherwise, and `:2745-2748` that the per-module
  run is exactly where the global-races class of bug hides (it was flaky for two
  modules - passing in isolation, failing roughly one workspace run in five).

  **What contract #5 actually prints.** This plan's first draft expected
  `"N of N suites at 0"` from `cpp/harness/run.sh` - a string that script has never
  printed (`grep "suites"` and `grep "total"` over its 897 lines: no match). It exists
  only as hand-written prose in `TODO.md:38`, which is exactly the drift class this plan
  exists to kill. **Todo 9 adds the trailer** (an `N of N suites at 0, M checks` line
  counted from every per-suite trailer - both spellings, see todo 9), which also makes
  `TODO.md:38` a generated value and serves IS-4. Until todo 9 lands, the contract is
  stated against what
  the script really prints: exit 0, zero `FAILURES:` lines, and each new suite's own
  `all ok: N checks, 0 failures` line.
- **The two measurements every module todo must produce:** its own live-line count and
  class list, by the protocol todo 2 lands (`tools/measure_units.py`), and the
  trial-translation output size. A unit that fails either is rejected with its
  evidence, and that rejection *completes* the todo.

## Execution strategy
### Parallel execution waves
> Two todos share a wave unless one reads what the other produces or both write the
> same file. Shared setup is ONE todo the others depend on; every edge names its reason.

* **Wave 1 - the measurement gate and the honesty infrastructure (todos 1-9 plus the git-decision todo 36).** Todos
  1, 2 and 3 are the shared setup everything else depends on; 4-8 fan out from them.
  Reason: every later wave's queue *membership* comes from todo 1's `WIN32` verdict and
  todo 2's protocol. (The twin todos 10-18 list only `Blocked by: 2, 3, 8, 9` - they do not
  depend on todo 1 - so "nothing in waves 2-5 can start" is true of waves 3-5 and of
  wave 4's tier-3 units, and deliberately **not** of the twins, whose queue membership
  is already fixed. The dependency matrix is authoritative.)
* **Wave 2 - the nine TD twins (todos 10-18).** Each writes its own
  `cpp/extracted/<m>_td/`, `rust/cnc_<m>_td/`, harness source and regen script, so the
  nine run in parallel on those. **Three things are shared and serialise**:
  `rust/Cargo.toml`'s members line and - per recipe step 9 - `cpp/harness/run.sh` and
  `TODO.md`, appended in one wave-tail pass. Reason: the recipe is proven; the only risk
  is the constants, and each unit measures its own independently.
* **Wave 3 - the five measured new-kind units (todos 19-23).** All five share a wave on
  their own files; `run.sh` and `TODO.md` serialise in the wave-tail pass (recipe step
  9a). Reason: each is a different *kind* (K4, K5 x2, Kx x2), so they share no reasoning
  and none reads another's output.
* **Wave 4 - the nine unclaimed no-class units and their measurement table (todos 24-33).** Each writes its own
  files and runs in parallel; `run.sh` and `TODO.md` serialise in the wave-tail pass.
  Todo 33 (the measurement table) runs FIRST and gates 24-32. Reason: each unit carries
  its own measurement gate, so a rejection in one does not block another.
* **Wave 5 - the object-model boundary (todos 34-35).** Serial after wave 4, because
  todo 34's experiment decides whether band 2 routes or states, and todo 33's verdicts
  must have settled every wave-4 unit first.
* **Wave 6 - final verification (F1-F4).** After all todos.

### Dependency matrix
| Todo | Writes (files, shared state) | Depends on (reason) | Blocks |
| --- | --- | --- | --- |
| 1 | `docs/hybrid-migration.md`'s `WIN32` verdict | 2 (the protocol it is measured with) | 4, 5, 24-32 |
| 2 | `tools/measure_units.py`, `cpp/measure_stubs/` | - | 1, 3, 10-33 |
| 3 | `tools/gen_todo.py`, `TODO.md` | 2 | 4, 5, 6, 7, 8, 9, 10-33 |
| 4 | the three docs' counts | 1, 3 | - |
| 5 | the denominator sentence in all three docs | 3 | 4 |
| 6 | `TODO.md`'s queue order | 1, 3 | - |
| 7 | `REDALERT/ft.cpp` (deleted), `.gitignore` | 3 | - |
| 8 | `rust/cnc_*/src/generated.rs` (conditional regen) | 3 | 10-32 |
| 9 | `cpp/harness/run.sh`'s summary tail and `TODO.md`'s harness row | 3 | every module todo (10-32), quoting the trailer in its acceptance |
| 10-18 | `cpp/extracted/<m>_td/`, `rust/cnc_<m>_td/`, harness, regen; shared: `rust/Cargo.toml` members line, `cpp/harness/run.sh`, `TODO.md` (appended at wave tail per recipe 9a) | 2, 3, 8, 9 | 34 |
| 19-23 | same shape, different modules | 2, 3, 8, 9 | 34 |
| 24-32 | same shape, different modules; todo 33 (the measurement table) gates them | 1, 2, 3, 8, 9, **(33 for 24-32)** | 34 |
| 33 | `docs/hybrid-migration.md`'s measurement table for the nine wave-4 units | 1, 2, 3, 8, 9 | 24-32, 34 |
| 34 | `docs/hybrid-migration.md`'s band-2 verdict + the PR-#348 experiment's result | 10-33 | 35 |
| 35 | `docs/hybrid-migration.md`'s band-3 boundary statement | 34 | - |
| 36 | the migration tree's git decision, or the recorded deferral | - | every `Commit: Y` todo |

## Todos
> Implementation + Test = ONE todo. Never separate.
<!-- APPEND TASK BATCHES BELOW THIS LINE WITH edit/apply_patch - never rewrite the headers above. -->

- [x] 1. Settle the `WIN32` build-symbol question with the preprocessor
  What to do / Must NOT do: Run `tools/measure_units.py` (from todo 2) over the five
  contested units - `REDALERT/CCDDE.CPP`, `DDE.CPP`, `INTERNET.CPP`, `STATS.CPP`,
  `TCPIP.CPP` - under BOTH flag sets: (a) `-DTRUE_FALSE_DEFINED` alone, and (b) the
  shipped `PreprocessorDefinitions` verbatim from `REDALERT/RedAlert.vcxproj`
  (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS;%(PreprocessorDefinitions)`
  - the `%(PreprocessorDefinitions)` tail is part of the string the shipped file
  actually carries, `RedAlert.vcxproj:71`).
  Record the own-live-line counts under each, and grep the whole tree for
  `#define WIN32` to state every place it is defined. **The review already found one the
  doc's premise misses: `TIBERIANDAWN/REAL.H:124` carries a live `#define WIN32`
  outside `WIN32LIB/`** (alongside `WIN32LIB/TIMER.H:39`, `WIN32LIB/wwstd.h:46` **and**
  `WIN32LIB/MODEMREG.H:18`, all of which the doc does not name; the whole-tree grep
  is what makes the list complete rather than this parenthetical). So todo 1's job is not to confirm the doc's
  premise but to test it: does anything a *game* `.CPP` includes reach `REAL.H`, and
  does that change the five units' readings? Record the answer either way, with the
  include chain that establishes it. Write ONE verdict sentence into
  `docs/hybrid-migration.md` naming which reading the shipped build supports and which
  five units move buckets if the answer flips. **If the verdict is reading (b)** - the
  four units recorded compiled-out (`CCDDE`, `DDE`, `INTERNET`, `TCPIP`) become live
  under the shipped defines: record all four in the disposition table as
  `live under shipped defines; unqueued this plan` with their measured own-live-line
  counts and close this todo - do not create migration rows; the next plan owns them.
  The verdict sentence names which of the two branches was taken. Must NOT edit the
  vendor tree, and must
  NOT quote the classifier's reason *label* - its `killer` string is initialised to
  `#if (0)` and never reassigned, so files with no `#if (0)` report it anyway.
  Closes: GAP-10
  Parallelization: Wave 1 | Blocked by: 2 | Blocks: 4, 5, 24-32
  References: `docs/hybrid-migration.md` (the "WIN32 defined only inside
  WIN32LIB/RAWFILE.H" claim, near the `dde`/`ccdde` disposition rows);
  `REDALERT/RedAlert.vcxproj`; `TIBERIANDAWN/TiberianDawn.vcxproj`;
  `tools/categorize_modules.py:main()`; `tools/categorize_modules.py:is_compiled_out()`
  Recommended task executor category: unspecified-low - one measured flag question, mechanical once the protocol lands
  Acceptance criteria: one sentence in the doc naming the flag set, the five units and
  their own-live-line counts under each reading, and a re-runnable command
  (`tools/measure_units.py --defines shipped REDALERT/STATS.CPP`)
  QA scenarios: happy - the verdict sentence matches `tools/measure_units.py
  --defines shipped REDALERT/STATS.CPP` printing **30 own live lines** (the
   umbrella-stripped expansion is 576 lines by `-P` non-blank count; 0 without
   `WIN32` - measured by the round-3 review's calibrated run of the protocol, which
   reproduces the five published counts exactly; the 284/286 an earlier round recorded
   is not reproducible under any flag set, and 576 is this RA unit's own stripped
   total, 578 the TD twin's). failure - a
  zero-own-line input (`REDALERT/ft.cpp` before todo 7 deletes it, or `CREW.CPP`)
  prints 0 rather than the umbrella's 17,373, proving the umbrella-stripped path.
  Evidence: `.omo/evidence/task-1-migrate-remaining-units.md`
  Commit: Y | docs(migration): settle the WIN32 build-symbol question with the preprocessor

- [x] 2. Land the measurement protocol as a repo tool
  What to do / Must NOT do: Write `tools/measure_units.py` reproducing the audit's
  protocol exactly: prepare the lowercased shadow tree via
  `tools/prepare_source.py --out /tmp/...` per game; preprocess with
  `clang++ -x c++ -std=gnu++14 -E -DTRUE_FALSE_DEFINED -UBIG_ENDIAN -P -I. -isystem
  win32lib -isystem <repo>/cpp/win32shim -I<repo>/cpp/measure_stubs`; measure BOTH the
  full expansion and the umbrella-stripped output (an empty `function.h` stub - the
  manoeuvre `tools/prepare_face.py` performs). Report own live lines and the `*Class`
  set. Ship the stub headers in `cpp/measure_stubs/` with a README naming each absent
  one. **One contested point, recorded rather than resolved, because it is this todo's
  whole job.** The round-2 evidence audit reported that the protocol as documented here
  **cannot preprocess any Red Alert umbrella unit**: glibc's `<endian.h>` defines
  `BIG_ENDIAN` *after* the command-line `-UBIG_ENDIAN`, which turns
  `REDALERT/DEFINES.H:562`'s `#ifdef BIG_ENDIAN` true and makes `#if SLUFF_BITS`
  (`sizeof` inside a preprocessor expression) fatal -- proven by the audit on
  `function.h`, `wwlib32.h`, `adpcm.cpp` and `stats.cpp`. The audit's fix is a shadowing
  `endian.h` (`#include_next <endian.h>` then `#undef BIG_ENDIAN/LITTLE_ENDIAN/
  PDP_ENDIAN`) placed first on the include path, which reproduces the four Tiberian Dawn
  figures exactly. **This plan's own earlier measurement run did produce Red Alert
  figures with `-UBIG_ENDIAN` alone**, so the two disagree and the disagreement is not
  resolvable from the plan -- todo 2 must settle it by running the protocol on one Red
  Alert umbrella unit both with and without the shadowing `endian.h`, recording which
  succeeds, and shipping whichever works. Every Red Alert figure in this plan (ADPCM,
  IPX, CONST, WOLSTRNG, WOL_GSUP, 2KEYFRAM, the reminder of the umbrella range) is
  provisional until it does -- which is what recipe step 1's rule already says.
  **If neither variant preprocesses the Red Alert umbrella unit, or neither reproduces
  all five published counts**, record `protocol inconclusive` in this todo's evidence
  file, close the todo as failed-at-gate, and STOP: todos 1 and 3 must not start, and
  every Red Alert figure in waves 3-4 is void until the protocol is fixed. This is the
  plan's one dead-end state, recorded here so a worker does not improvise past it.

  **The count is 14, not 22** - an independent derivation found these 14:
  `conio.h`, `mgenord.h`, `mplib.h`, `mplpc.h`, `nspapi.h`, `objbase.h`, `process.h`,
  `rtq.h`, `services.h`, `svcguid.h`, `sys\timeb.h`, `windowsx.h`, `wsipx.h` and
  `..\wwflat32\include\keyboard.h` (the last two spelled with a literal backslash, as
  the `#include` demands). Derive the set by iterating clang rather than trusting the
  number. Validate by reproducing the repo's own published counts: `FACE.CPP`
  67, `INTRO.CPP` 4, `NULLDLG.CPP` 1, `CCMPATH.CPP` 16, `CCTEN.CPP` 35. Must NOT edit
  the vendor tree and must NOT report preprocessor lines as a unit's own live lines.
  Closes: GAP-9
  Parallelization: Wave 1 | Blocked by: - | Blocks: 1, 3, 10-33
  References: `tools/prepare_source.py` (docstring, the case-insensitivity reason);
  `tools/prepare_face.py`; `docs/hybrid-migration.md:2067, :2101-2107, :2499, :2500`
  (the five published counts: face 67 at :2499, intro 4 at :2067, nulldlg 1 at
  :2105, ccmpath 16 at :2101, ccten 35 at :2500); `.omo/drafts/migrate-remaining-units.md` ("The exact
  preprocessor command, and why the literal one cannot work here")
  Recommended task executor category: unspecified-high - a new shared tool the later waves are planned against
  Acceptance criteria: `python3 tools/measure_units.py --validate` prints all five
  published counts and exits 0; `python3 tools/measure_units.py face.cpp` prints 67 own
  live lines and 0 classes
  QA scenarios: happy - the validate run matches all five counts exactly. failure -
  dropping `-UBIG_ENDIAN` fails validation naming the `defines.h:563` `SLUFF_BITS`
  error, not a silently wrong number.
  Evidence: `.omo/evidence/task-2-migrate-remaining-units.md`
  Commit: Y | tools(migration): land the measurement protocol, validated against the published counts

- [x] 3. Extend `tools/gen_todo.py` to assert every count, and regenerate `TODO.md`
  What to do / Must NOT do: Extend the generator to assert, exiting non-zero on drift:
  the migrated-module count (crates minus `cnc_support`), the regen-script count, the
  differential-harness count, the per-row verdict counts from
  `tools/categorize_modules.py`, the reproduce contract's coverage
  (`covered == total`), the denominator, **and the two test counts** - the generator
  runs `cargo test --release --workspace --tests --manifest-path rust/Cargo.toml` and
  `cargo test --workspace --tests --manifest-path rust/Cargo.toml` and asserts their
  `passed` totals. That is the drift row the review named as having no closing todo:
  without it a hand-written `TODO.md` test count survives every other assertion.
  Keep the existing harness/regen coverage check. Regenerate `TODO.md` from the output. Make every doc number a *generated
  string* wherever a generator can own it. Must NOT hand-write a count afterwards.
  Closes: GAP-8
  Parallelization: Wave 1 | Blocked by: 2 | Blocks: 4, 5, 6, 7, 8, 9, 10-33
  References: `tools/gen_todo.py` (the existing coverage assertions);
  `tools/reproduce_all.sh:74-86` (the coverage check to reuse); `TODO.md`;
  `.omo/drafts/migrate-remaining-units.md`'s DRIFT INVENTORY rows A-J
  Recommended task executor category: unspecified-high - extending the generator that owns every count
  Acceptance criteria: `python3 tools/gen_todo.py` exits 0 and prints a line per
  asserted count; editing `TODO.md:7`'s migrated count by one and re-running exits
  non-zero naming the drift
  QA scenarios: happy - the generator exits 0 with every count printed. failure - a
  hand-edited count makes it exit 1 naming the file and the expected value.
  Evidence: `.omo/evidence/task-3-migrate-remaining-units.md`
  Commit: Y | tools(migration): assert every doc count so drift fails a command

- [x] 4. Reconcile the eleven doc contradictions from the generated counts
  What to do / Must NOT do: The eleven contradictions are the draft's DRIFT INVENTORY
  rows A-J plus the TODO cross-reference; this todo owns eight of the ten rows plus the
  cross-reference, and this sentence is the count's one definition: (A) `cnc_mp` 1,188 vs 162; (B) regen
  56 vs 45 vs 56; (C) the harness total living only in `TODO.md`; (D) `function.h` 286
  vs 277; (E) ready 57 vs 48 vs 45; (F) compiled-out 44 vs 26 vs "22 more"; (H) "58
  modules" vs "58 crates = 57 modules" vs README's 54 differential rows; (J) the
  reproduce row hand-written twice; plus the cross-reference: `docs/hybrid-migration.md` mentioning "TODO"
  zero times while `TODO.md` names it as its evidence source. (G) the denominator is
  todo 5's row and (I) the test count is todo 3's row - not re-fixed here. Every
  replacement number comes from todo 3's generator. Must NOT introduce a new hand-written count, and must
  NOT delete a historical record - superseded numbers get a note, not a removal.
  Closes: GAP-2
  Parallelization: Wave 1 | Blocked by: 1, 3 | Blocks: -
  References: `README.md:47` vs `docs/hybrid-migration.md:27` (A); `README.md:200`,
  `docs/hybrid-migration.md:2771` (B); `TODO.md:38` (C); `README.md:128`,
  `docs/hybrid-migration.md:2702` vs `TODO.md:123` (D);
  `docs/hybrid-migration.md:1354,1378,1825,2486` (E); `README.md:118`,
  `docs/hybrid-migration.md:2481` (F); `README.md:30`, `TODO.md:47` (H)
  Recommended task executor category: writing - a documentation reconciliation from generated numbers
  Acceptance criteria: a grep for each superseded number returns only lines carrying a
  "superseded by <generator line>" note, and todo 3's generator exits 0
  QA scenarios: happy - every row reconciled and the generator passes. failure -
  reverting one row makes the generator exit 1, proving the reconciliation is held by
  the command and not by the prose.
  Evidence: `.omo/evidence/task-4-migrate-remaining-units.md`
  Commit: Y | docs(migration): reconcile the eleven count contradictions from the generator

- [x] 5. Publish the denominator with its definition (D1)
  What to do / Must NOT do: Write the single defined denominator sentence into all
  three docs (`README.md`, `docs/hybrid-migration.md`, `TODO.md`) stating: **57 migrated
  modules of 428 top-level translation units (271 Red Alert + 157 Tiberian Dawn); a
  further 66 shipped units sit in `WIN32LIB/` (58) or carry mixed-case names (8) and
  are recorded, not attempted** (67 before todo 7 deleted the stray probe
  `REDALERT/ft.cpp`, one of the 9 mixed-case files). Add the full decomposition
  sentence to `docs/hybrid-migration.md`: **494 `.cpp` files on disk (any case, any
  depth) = 428 top-level `.CPP` translation units + 58 `WIN32LIB/` units + 8
  mixed-case top-level names** — the 66 the classifier's `glob("*.CPP")` never sees.
  Must NOT hand-write a count afterwards; the generator (todo 3) owns every number.
  Must NOT delete historical records — superseded numbers get a note, not a removal.
  Evidence: `.omo/evidence/task-5-migrate-remaining-units.md`
  Commit: Y | docs(migration): publish the denominator with its definition
- [x] 6. Reorder `TODO.md`'s queue by measured cost, and move band 3 out of it (D2)
  What to do / Must NOT do: Rewrite `TODO.md`'s queue to measured order per plan
  lines 480-511. The queue now leads with the WIN32/denominator gate (0), then the
  nine TD twins (1), then the four measured new-kind units (2: lzwotraw, rand
  RA+TD, getcpu, cominit), then the nine unclaimed no-class units (3), then the
  object-model boundary (4). The band-3 units (turret, stats, tracker,
  ABSTRACT.CPP, FootClass/TechnoClass core) are moved into a separate "Band 3 —
  the object-model wall (measured, not queued)" section with their measured
  counts. The goto count is corrected to "9 units / 26 live statements (24 at
  statement position and 2 as an if body; 39 including the compiled-out
  DIBFILE.CPP; 22 the Red-Alert-only subset)". The historical queue is preserved
  with a superseded note. Must NOT hand-write counts; the generator (todo 3)
  owns every number. Must NOT delete historical records.
  Evidence: `.omo/evidence/task-6-migrate-remaining-units.md`
  Commit: Y | docs(migration): reorder TODO.md queue by measured cost, move band 3 out
- [x] 7. Delete the stray probe and the compile artifacts, and gitignore them
  What to do / Must NOT do: Delete `CnC_Remastered_Collection/REDALERT/ft.cpp` (my own
  probe: `int main() { StageClass s; s.Set_Rate(5); ... }`) and the root-level
  `coord.o`, `door.o`, `fly.o`. Add `*.o` to `.gitignore` so a future compile probe
  cannot silently dirty the tree. Verify the vendor tree is otherwise byte-identical to
  pristine for every file this project has touched, by md5-comparing against
  `/home/hyperion/.local/share/Steam/steamapps/common/CnCRemastered/SOURCECODE/<GAME>/`.
  Must NOT delete any shipped file, and must NOT touch `src/main.rs` (pre-existing).
  Closes: GAP-7
  Parallelization: Wave 1 | Blocked by: 3 | Blocks: -
  References: `CnC_Remastered_Collection/REDALERT/ft.cpp`; the pristine source tree at
  `/home/hyperion/.local/share/Steam/.../SOURCECODE/`; `.gitignore`
  Recommended task executor category: quick - mechanical deletion plus a gitignore line
  Acceptance criteria: `find . -name '*.o' -not -path './rust/target/*'` returns
  nothing; `REDALERT/ft.cpp` is gone; **and the pristine-tree md5 check is conditional
  on that tree existing** - if `/home/hyperion/.local/share/Steam/.../SOURCECODE/
  <GAME>/` is absent, the fallback is the vendor repo own git
  (`git -C CnC_Remastered_Collection status --porcelain`, which must list only the
  `FTIMER.H` CRLF artifact and nothing else), so the check never silently vacua
  against a machine that has no Steam install
  QA scenarios: happy - no `.o`, no `ft.cpp`, every touched vendor file md5-matches
  pristine. failure - an intentional re-creation of `coord.o` makes the find command
  return it, proving the check catches a stray artifact rather than passing vacuously.
  Evidence: `.omo/evidence/task-7-migrate-remaining-units.md`
  Commit: Y | chore(migration): remove the stray probe and compile artifacts, gitignore them

- [x] 8. Regenerate everything if the measurement found a translation-affecting change, and re-green all five contracts
  What to do / Must NOT do: Only if todo 2 found a change that alters the normaliser or
  a checked-in `generated.rs` (the `-UBIG_ENDIAN` host repair is a *measurement* flag,
  not a translation one, so this todo is conditional): re-run every
  `tools/regen_*.sh`, confirm `tools/reproduce_all.sh` reports
  `covered: <total> of <total>` with 0 differs and 0 failed, and confirm the
  whole-workspace test run in both profiles is green. If no translation-affecting
  change is needed, close this todo with the evidence that none was. Must NOT
  hand-edit any `generated.rs`.
  Closes: GAP-2 (the contract-honesty half)
  Parallelization: Wave 1 | Blocked by: 3 | Blocks: 10-32
  References: `tools/normalize_cpp2rust.py:1287-1330` (the 27-phase chain);
  `tools/reproduce_all.sh` (its `covered` line counts files left byte-identical - a
  module with no regen script is caught by `tools/gen_todo.py`'s per-crate regen
  assertion instead, a property the round-3 review verified in a sandbox);
  `README.md:112` (the precedent - the
  `malloc_usable_size` rename forced a full regeneration once already)
  Recommended task executor category: quick - a conditional re-run of the existing scripts
  Acceptance criteria: either "no translation-affecting flag change" recorded with the
  measurement output that establishes it, or all five contracts green with
  `reproduce_all.sh` printing `covered: N of N`
  QA scenarios: happy - all five contracts green and full coverage. failure - reverting
  one `generated.rs` to a stale copy makes `reproduce_all.sh` exit 1 naming the module.
  Evidence: `.omo/evidence/task-8-migrate-remaining-units.md`
  Commit: N | conditional - commit only if a regeneration actually lands

### THE PER-MODULE RECIPE (todos 10-32 all use it; each todo's "What to do" cites this recipe with its deltas)

**Prerequisites:** `clang++` on PATH (todo 2 validates the version), and the production
translator at `/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust` - the default every
`tools/regen_*.sh` line 16 carries, overridable via `CPP2RUST`. Verify
`cpp2rust --help` exits 0 before starting wave 2.

Every module todo performs, in order:

1. **Measure** with `tools/measure_units.py` (todo 2): own live-line count and the
   `*Class` set, umbrella stripped. **The per-unit figure quoted in a todo's header is
   PROVISIONAL**: it came from two different draft measurements (a syntactic count and
   an umbrella-stripped preprocessor count) that disagree for several units. **The
   value `tools/measure_units.py` prints is AUTHORITATIVE**, and every disagreement is
   recorded in the todo's evidence file with both numbers and which protocol each used.
   **If the measured class set is non-empty, STOP** - the unit is band 1 or band 3, not
   this queue - and record the rejection with the counts as this todo's completed
   evidence. If the own live lines are 0, record "no code to migrate" with the count.
2. **Trial-translate** with `cpp2rust --model=unsafe --dir=. -o <m>.raw.rs` against
   the prepared shadow tree, and record the output size. A closure that cannot parse
   is a rejection, not a stall.
3. **Extract** to `cpp/extracted/<m>/` (lowercase): the `.cpp`, its header, and the
   closure headers the measurement named. Route `#include "function.h"` at the
   module's own header (`#include "<m>.h"`), then insert `#include "<m>stub.h"` right
   after the `#ifndef` guard (K1). For a twin, the extraction is
   `cpp/extracted/<m>_td/` and the crate `rust/cnc_<m>_td/`.
4. **Write the stub** carrying **exactly** the closure the measurement named - no
   more. If a closure member carries behaviour, it is spelled as a definition and the
   stub becomes a second TU in `compile_commands.json` (the `door`/`doorstub.cpp`
   shape). Win32 widths (`long`, `unsigned long`, `__int64`, `COORDINATE`, `CELL`)
   are pinned in **every** source the closure carries.
5. **Write `tools/prepare_<m>.py`** asserting: the umbrella is gone from every source;
   the extraction compiles to **0 errors** under the exact flags
   `compile_commands.json` uses; every member survives; and the stub carries exactly
   the closure the source reaches (word-matched in both). Idempotent by guarding every
   rewrite and asserting the **post** state, not the reduction.
6. **Write `tools/regen_<m>.sh`** - the stages verbatim (eight, not six; the
   original "six steps" wording came from the draft and is corrected here): prepare ->
   write `compile_commands.json` -> `rm -f <m>.raw.rs` -> cpp2rust -> normalize -> patch
   -> copy both files -> cleanup. The cpp2rust invocation is **exactly**
   `--model=unsafe --dir=. -o <m>.raw.rs` and nothing else.
7. **Write `tools/patch_<m>_output.py`** asserting shape before any rewrite (every
   member, every overload count, every shipped constant **value**), then publish,
   flatten a base into a derived, restore dropped constructors, re-bind unions the
   flattening dropped, narrow to the shipped width, pack bitfields by hand, spell a
   missing body, or route a dangling call onto an already-migrated crate - finishing
   with no-libc-or-shim-routed and braces balanced.
8. **Create the crate**: `Cargo.toml` (`version = "0.1.0"`, `edition = "2021"`,
   `license = "GPL-3.0-or-later"`, explicit `[lib] path = "src/lib.rs"`,
   `crate-type = ["staticlib", "lib"]`, path deps on `cnc_support` plus any
   already-migrated crate a call routes to), `src/lib.rs` (a safe wrapper plus
   `#[no_mangle] pub unsafe extern "C"` ABI), `src/generated.rs` and
   `generated/<m>.raw.rs` both checked in by the regen script, and
   `tests/parity.rs`. Register the crate by staging its name for the wave-tail
   members-line append (step 9a) - do not edit `rust/Cargo.toml` inside this todo.
9. **Write `cpp/harness/<m>_diff.cpp`** to the conventions: `#define private public`
   around the shipped header; a plain `extern "C"` ABI list matching the Rust side;
   `check`/`check_eq` helpers bumping two counters in an anonymous namespace with a
   **monotonic case index**; the `c_side`/`rust_side` `Snapshot` pair, structurally
   identical, same inputs and same reads, only the entry point differing; every
   recorded value checked against **both** sides; and the trailer
   `all ok: N checks, 0 failures` / `FAILURES: N checks, M failures` with exit 0/1.
   Add its entry to `cpp/harness/run.sh` in the established shape.
9a. **Append `rust/Cargo.toml`'s members line, `cpp/harness/run.sh` and `TODO.md`,
   serially.** Those **three** are the plan's shared writes -- every module todo edits
   all three (step 8 appends its crate to the one members array, step 9 adds its harness
   entry), so under the parallelism rule above ("two todos share a wave unless both write
   the same file") no two module todos can hold the same wave with an *unconditional*
   append. **The rule
   this plan applies: those appends happen at the tail of each wave, in one serial
   pass, after the wave's other work is green.** A worker in the middle of a module
   todo leaves its `run.sh` entry un-appended and its `TODO.md` count un-regenerated,
   and the wave-tail pass - which runs `cpp/harness/run.sh` and `tools/gen_todo.py` and
   fails if either is inconsistent - appends them all. This is the same discipline the
   repo already applies to `rust/Cargo.toml`'s members line, and it is what stops a
   half-appended entry from failing a sibling's contract run, or a lost append from
   leaving a migrated module's harness never executed.
10. **Green the contracts the module owns**: its own suite binary, plus `cargo build`,
   `cargo test` in both profiles and `tools/reproduce_all.sh`. The **`run.sh` entry, the
   `TODO.md` count and the members-line append land in the wave-tail pass per step 9a**,
   not inside the module todo -- otherwise step 10 contradicts 9a and a wave of nine
   parallel twins each rewrites the same files.

**The evidence rule (IS-2):** a module is not done until it has BOTH halves - a C++
differential harness AND Rust-side tests. A crate with one and not the other is
incomplete, and `docs/hybrid-migration.md:2732-2737` records two crates that once
shipped that way and were caught by an audit, not a test.


- [x] 9. Make `cpp/harness/run.sh` print the summary the contracts quote
  What to do / Must NOT do: Append a tail to `cpp/harness/run.sh` that counts
  `==> running` markers and per-suite trailers in both spellings (the prefixed
  `all ok:`/`FAILURES:` form and the bare `N checks, M failures` form), and prints
  `==> N of N suites at 0, M checks`. The tail runs the whole script through a
  `tee` into a private log, closes the pipe write end after the last suite, and
  waits for `tee` to finish guaranteeing the log is complete. It invokes
  `tools/harness_summary.sh` on that log, which counts both trailer spellings,
  asserts every suite left a trailer, and asserts zero failures — if either
  assertion fails it prints an error to stderr and exits 1, so no path prints
  `at 0` alongside a `FAILURES:` line. The failure path is correct: `set -euo
  pipefail` makes a failing suite abort the script before the tail runs; the tail
  is proven separately on the captured log. Add `tools/harness_summary.sh` as a
  standalone counter. Extend `tools/gen_todo.py` with `harness_counts()` that
  runs the same counter on the captured log; the harness row in `TODO.md` is now
  generated from the run's own output (checks total, failures, suite count). The
  generator runs the whole workspace differential harness (2-hour timeout) as the
  third contract. Must NOT hand-write the harness row afterwards. Must NOT print
  `at 0` when failures exist.
  Evidence: `.omo/evidence/task-9-migrate-remaining-units.md`
  Commit: Y | tools(harness): print the summary the contracts quote
- [x] 10. Migrate the Tiberian Dawn twin of `COORD`
  What to do / Must NOT do: THE PER-MODULE RECIPE, with these deltas: measure
  `TIBERIANDAWN/COORD.CPP` (the shipped twin - **not** the RA source; the RA copy is
  what `rust/cnc_coord/` already migrates, and transcribing it here would carry the RA
  `HOUSE_GOOD`=8 into the TD crate, the exact failure this todo forbids at the hazard
  below. Its own live lines are quoted provisionally as 303; the umbrella-stripped
  count measured during review is 313 for the RA copy and 177 for the TD one, and the
  measured value is authoritative - reaches `COORD_COMPOSITE`, `CELL_COMPOSITE`,
  `LEPTON_COMPOSITE`, `Rect`, `TargetClass`, `Direction`); extraction
  `cpp/extracted/coord_td/`; crate `rust/cnc_coord_td/`; harness
  `cpp/harness/coord_td_diff.cpp`; regen `tools/regen_coord_td.sh`. The twin's
  constants and the source of its risk: The TD twin's `MAP_CELL_W`/`MAP_CELL_H` and its
  `Cells`/`Cell` field order; do not assume the RA values.
  **The twin's real hazard is its constants** - `cnc_intro_td` exists as a separate
  crate precisely because `HOUSE_GOOD` is 0 there and 8 in Red Alert, and a constant
  carried over assigns a different house and a different scenario slot. Must NOT assume
  the RA crate's constants, and must NOT suppress a constant that disagrees - the
  post-pass asserts the shipped value and fails on a disagreement. Sweep: the coordinate
  and cell grids, the lepton distance, both point movers, both spillage lists.
  **This todo's first step is to read todo 33's verdict for this unit. If the verdict
  is REJECTED, close this todo by recording that verdict and its counts in
  `docs/hybrid-migration.md`'s disposition table - a rejection with evidence is a
  completed todo.** Closes: GAP-5
  Parallelization: Wave 2 | Blocked by: 2, 3, 8, 9 | Blocks: 34
  References: `TIBERIANDAWN/COORD.CPP` (the shipped twin); `rust/cnc_coord/` (the RA
  crate whose recipe is reused -
  read its `src/lib.rs` docstring, `tools/prepare_*.py`, `tools/patch_*.py`);
  `tools/regen_*.sh` (the eight-step template); `rust/cnc_coord/tests/parity.rs` (the
  expectations to re-derive, not copy)
  Recommended task executor category: unspecified-high - a full module migration on a
  proven recipe
  Acceptance criteria: both halves exist (`cpp/harness/coord_td_diff.cpp` and
  `rust/cnc_coord_td/tests/parity.rs`); all five contracts green with the new suite's
  `all ok: N checks, 0 failures` line and `reproduce_all.sh` reporting
  `covered: N of N`; the twin's constants asserted equal to the shipped values in
  `tools/patch_coord_td_output.py`
  QA scenarios: happy - the sweep passes and the harness's case count matches the
  planned one. failure - injecting a wrong constant into the stub makes
  `tools/patch_coord_td_output.py` exit non-zero naming it, proving the assertion holds.
  Evidence: `.omo/evidence/task-10-migrate-remaining-units.md`
  Commit: Y | feat(rust): migrate the COORD twin as cnc_coord_td
- [x] 11. Migrate the Tiberian Dawn twin of `DOOR`
  What to do / Must NOT do: THE PER-MODULE RECIPE, with these deltas: measure
  `TIBERIANDAWN/DOOR.CPP` (own live lines: 63 own live lines; `StageClass`,
  `CDTimerClass<FrameTimerClass>`, `FTIMER.H`); extraction `cpp/extracted/door_td/`; crate
  `rust/cnc_door_td/`; harness `cpp/harness/door_td_diff.cpp`; regen
  `tools/regen_door_td.sh`. The twin's constants and the source of its risk: the same
  `FTIMER.H` dependent-base repair - apply `prepare_door.py`'s `QUALIFIED_SITES` to the TD
  `FTIMER.H` (the 16-site count is right, `QUALIFIED_SITES` has 16 entries; **19 errors
  to 0 is the Red Alert record** - `docs/hybrid-migration.md:2000, 2008, 2289, 2513,
  2642` - and the TD count is unestablished until this todo measures it).
  **The twin's real hazard is its constants** - `cnc_intro_td` exists as a separate
  crate precisely because `HOUSE_GOOD` is 0 there and 8 in Red Alert, and a constant
  carried over assigns a different house and a different scenario slot. Must NOT assume
  the RA crate's constants, and must NOT suppress a constant that disagrees - the
  post-pass asserts the shipped value and fails on a disagreement. Sweep: every
  rate/stage pair through both open and close, frame by frame, plus the shipped quirks.
  Closes: GAP-5
  Parallelization: Wave 2 | Blocked by: 2, 3, 8, 9 | Blocks: 34
  References: `TIBERIANDAWN/DOOR.CPP` (the shipped twin); `rust/cnc_door/` (the RA crate
  whose recipe is reused -
  read its `src/lib.rs` docstring, `tools/prepare_*.py`, `tools/patch_*.py`);
  `tools/regen_*.sh` (the eight-step template); `rust/cnc_door/tests/parity.rs` (the
  expectations to re-derive, not copy)
  Recommended task executor category: unspecified-high - the twin needs the FTIMER.H
  vendor-header repair re-applied
  Acceptance criteria: both halves exist (`cpp/harness/door_td_diff.cpp` and
  `rust/cnc_door_td/tests/parity.rs`); all five contracts green with the new suite's
  `all ok: N checks, 0 failures` line and `reproduce_all.sh` reporting
  `covered: N of N`; the twin's constants asserted equal to the shipped values in
  `tools/patch_door_td_output.py`
  QA scenarios: happy - the sweep passes and the harness's case count matches the
  planned one. failure - injecting a wrong constant into the stub makes
  `tools/patch_door_td_output.py` exit non-zero naming it, proving the assertion holds.
  Evidence: `.omo/evidence/task-11-migrate-remaining-units.md`
  Commit: Y | feat(rust): migrate the DOOR twin as cnc_door_td
- [x] 13. Migrate the Tiberian Dawn twin of `FLASHER`
  What to do / Must NOT do: THE PER-MODULE RECIPE, with these deltas: measure
  `TIBERIANDAWN/FLASHER.CPP` (own live lines: 31 own live lines; only `HOUSE_COUNT` and
  `NoInitClass`); extraction `cpp/extracted/flasher_td/`; crate
  `rust/cnc_flasher_td/`; harness `cpp/harness/flasher_td_diff.cpp`; regen
  `tools/regen_flasher_td.sh`. The twin's constants and the source of its risk: none -
  the closure is the same two spellings; the risk is entirely the constants.
  **The twin's real hazard is its constants** - `cnc_intro_td` exists as a separate
  crate precisely because `HOUSE_GOOD` is 0 there and 8 in Red Alert, and a constant
  carried over assigns a different house and a different scenario slot. Must NOT assume
  the RA crate's constants, and must NOT suppress a constant that disagrees - the
  post-pass asserts the shipped value and fails on a disagreement. Sweep: the arming
  clamp over every house count.
  Closes: GAP-5
  Parallelization: Wave 2 | Blocked by: 2, 3, 8, 9 | Blocks: 34
  References: `TIBERIANDAWN/FLASHER.CPP` (the shipped twin); `rust/cnc_flasher/` (the RA
  crate whose recipe is reused -
  read its `src/lib.rs` docstring, `tools/prepare_*.py`, `tools/patch_*.py`);
  `tools/regen_*.sh` (the eight-step template); `rust/cnc_flasher/tests/parity.rs` (the
  expectations to re-derive, not copy)
  Recommended task executor category: unspecified-high - a full module migration on a
  proven recipe
  Acceptance criteria: both halves exist (`cpp/harness/flasher_td_diff.cpp` and
  `rust/cnc_flasher_td/tests/parity.rs`); all five contracts green with the new suite's
  `all ok: N checks, 0 failures` line and `reproduce_all.sh` reporting
  `covered: N of N`; the twin's constants asserted equal to the shipped values in
  `tools/patch_flasher_td_output.py`
  QA scenarios: happy - the sweep passes and the harness's case count matches the
  planned one. failure - injecting a wrong constant into the stub makes
  `tools/patch_flasher_td_output.py` exit non-zero naming it, proving the assertion holds.
  Evidence: `.omo/evidence/task-13-migrate-remaining-units.md`
  Commit: Y | feat(rust): migrate the FLASHER twin as cnc_flasher_td
- [x] 14. Migrate the Tiberian Dawn twin of `FLY`
  What to do / Must NOT do: THE PER-MODULE RECIPE, with these deltas: measure
  `TIBERIANDAWN/FLY.CPP` (own live lines: 28 own live lines; `MPHType`, `PIXEL_LEPTON_W`,
  `Coord_Move`, `fixed(int,int)`); extraction `cpp/extracted/fly_td/`; crate
  `rust/cnc_fly_td/`; harness `cpp/harness/fly_td_diff.cpp`; regen
  `tools/regen_fly_td.sh`. The twin's constants and the source of its risk: `Coord_Move`
  's body routes onto `cnc_coord`, so the crate depends on it - which makes this twin
  the first cross-crate twin.
  **The twin's real hazard is its constants** - `cnc_intro_td` exists as a separate
  crate precisely because `HOUSE_GOOD` is 0 there and 8 in Red Alert, and a constant
  carried over assigns a different house and a different scenario slot. Must NOT assume
  the RA crate's constants, and must NOT suppress a constant that disagrees - the
  post-pass asserts the shipped value and fails on a disagreement. Sweep: `div` over
  every numerator, the throttle over every setting, forty frames of accumulator, the
  edge, every facing.
  Closes: GAP-5
  Parallelization: Wave 2 | Blocked by: 2, 3, 8, 9 | Blocks: 34
  References: `TIBERIANDAWN/FLY.CPP` (the shipped twin); `rust/cnc_fly/` (the RA crate
  whose recipe is reused - read its `src/lib.rs` docstring, `tools/prepare_*.py`,
  `tools/patch_*.py`); `tools/regen_*.sh` (the eight-step template);
  `rust/cnc_fly/tests/parity.rs` (the expectations to re-derive, not copy)
  Recommended task executor category: unspecified-high - the twin routes a call across
  crates, a new shape
  Acceptance criteria: both halves exist (`cpp/harness/fly_td_diff.cpp` and
  `rust/cnc_fly_td/tests/parity.rs`); all five contracts green with the new suite's
  `all ok: N checks, 0 failures` line and `reproduce_all.sh` reporting `covered: N of N`;
  the twin's constants asserted equal to the shipped values in
  `tools/patch_fly_td_output.py`
  QA scenarios: happy - the sweep passes and the harness's case count matches the
  planned one. failure - injecting a wrong constant into the stub makes
  `tools/patch_fly_td_output.py` exit non-zero naming it, proving the assertion holds.
  Evidence: `.omo/evidence/task-14-migrate-remaining-units.md`
  Commit: Y | feat(rust): migrate the FLY twin as cnc_fly_td
- [x] 15. Migrate the Tiberian Dawn twin of `FUSE`
  What to do / Must NOT do: THE PER-MODULE RECIPE, with these deltas: measure
  `TIBERIANDAWN/FUSE.CPP` (own live lines: no checked-in artifact carries a figure -
  quoted provisionally as unmeasured, and the value `tools/measure_units.py` prints is
  authoritative; the closure's tenth member, `FileClass`, is the non-virtual POSIX
  spelling that `cpp/extracted/fuse/fusestub.h:110` declares - `xstub.h` belongs to the
  `xstraw` family, and the round-1 review named the wrong crate); extraction
  `cpp/extracted/fuse_td/`; crate `rust/cnc_fuse_td/`; harness
  `cpp/harness/fuse_td_diff.cpp`; regen `tools/regen_fuse_td.sh`. The twin's constants
  and the source of its risk: `Distance` is carved out of `COORD.CPP` - and `cnc_coord`
  already owns that arithmetic, so route rather than duplicate.
  **The twin's real hazard is its constants** - `cnc_intro_td` exists as a separate
  crate precisely because `HOUSE_GOOD` is 0 there and 8 in Red Alert, and a constant
  carried over assigns a different house and a different scenario slot. Must NOT assume
  the RA crate's constants, and must NOT suppress a constant that disagrees - the
  post-pass asserts the shipped value and fails on a disagreement. Sweep: the round trip
  through both halves, which is where the stdio-buffering defect was caught.
  Closes: GAP-5
  Parallelization: Wave 2 | Blocked by: 2, 3, 8, 9 | Blocks: 34
  References: `TIBERIANDAWN/FUSE.CPP` (the shipped twin); `rust/cnc_fuse/` (the RA crate
  whose recipe is reused - read its `src/lib.rs` docstring, `tools/prepare_*.py`,
  `tools/patch_*.py`); `tools/regen_*.sh` (the eight-step template);
  `rust/cnc_fuse/tests/parity.rs` (the expectations to re-derive, not copy)
  Recommended task executor category: unspecified-high - the twin routes onto cnc_coord
  rather than duplicating it
  Acceptance criteria: both halves exist (`cpp/harness/fuse_td_diff.cpp` and
  `rust/cnc_fuse_td/tests/parity.rs`); all five contracts green with the new suite's
  `all ok: N checks, 0 failures` line and `reproduce_all.sh` reporting `covered: N of N`;
  the twin's constants asserted equal to the shipped values in
  `tools/patch_fuse_td_output.py`
  QA scenarios: happy - the sweep passes and the harness's case count matches the
  planned one. failure - injecting a wrong constant into the stub makes
  `tools/patch_fuse_td_output.py` exit non-zero naming it, proving the assertion holds.
  Evidence: `.omo/evidence/task-15-migrate-remaining-units.md`
  Commit: Y | feat(rust): migrate the FUSE twin as cnc_fuse_td
- [x] 16. Migrate the Tiberian Dawn twin of `INI`
  What to do / Must NOT do: THE PER-MODULE RECIPE, with these deltas: measure
  `TIBERIANDAWN/INI.CPP` (own live lines: the Straw/Pipe half; the closure compiles
  `lzw`); extraction `cpp/extracted/ini_td/`; crate `rust/cnc_ini_td/`; harness
  `cpp/harness/ini_td_diff.cpp`; regen `tools/regen_ini_td.sh`. The twin's constants and
  the source of its risk: the TD `_ini` section names and the `Whom` global's spelling.
  **The twin's real hazard is its constants** - `cnc_intro_td` exists as a separate
  crate precisely because `HOUSE_GOOD` is 0 there and 8 in Red Alert, and a constant
  carried over assigns a different house and a different scenario slot. Must NOT assume
  the RA crate's constants, and must NOT suppress a constant that disagrees - the
  post-pass asserts the shipped value and fails on a disagreement. Sweep: a full INI
  round trip over every shipped section form.
  Closes: GAP-5
  Parallelization: Wave 2 | Blocked by: 2, 3, 8, 9 | Blocks: 34
  References: `TIBERIANDAWN/INI.CPP` (the shipped twin); `rust/cnc_ini/` (the RA crate
  whose recipe is reused - read its `src/lib.rs` docstring, `tools/prepare_*.py`,
  `tools/patch_*.py`); `tools/regen_*.sh` (the eight-step template);
  `rust/cnc_ini/tests/parity.rs` (the expectations to re-derive, not copy)
  Recommended task executor category: unspecified-high - a full module migration on a
  proven recipe
  Acceptance criteria: both halves exist (`cpp/harness/ini_td_diff.cpp` and
  `rust/cnc_ini_td/tests/parity.rs`); all five contracts green with the new suite's
  `all ok: N checks, 0 failures` line and `reproduce_all.sh` reporting `covered: N of N`;
  the twin's constants asserted equal to the shipped values in
  `tools/patch_ini_td_output.py`
  QA scenarios: happy - the sweep passes and the harness's case count matches the
  planned one. failure - injecting a wrong constant into the stub makes
  `tools/patch_ini_td_output.py` exit non-zero naming it, proving the assertion holds.
  Evidence: `.omo/evidence/task-16-migrate-remaining-units.md`
  Commit: Y | feat(rust): migrate the INI twin as cnc_ini_td
- [x] 17. Migrate the Tiberian Dawn twin of `MIXFILE`
  What to do / Must NOT do: THE PER-MODULE RECIPE, with these deltas: measure
  `TIBERIANDAWN/MIXFILE.CPP` (own live lines: the MIX archive reader; `Digest` and the
  five width pins); extraction `cpp/extracted/mixfile_td/`; crate `rust/cnc_mixfile_td/`;
  harness `cpp/harness/mixfile_td_diff.cpp`; regen `tools/regen_mixfile_td.sh`. The
  twin's constants and the source of its risk: the TD MIX header's `crc` field order and
  its `Flags` defaults.
  **The twin's real hazard is its constants** - `cnc_intro_td` exists as a separate
  crate precisely because `HOUSE_GOOD` is 0 there and 8 in Red Alert, and a constant
  carried over assigns a different house and a different scenario slot. Must NOT assume
  the RA crate's constants, and must NOT suppress a constant that disagrees - the
  post-pass asserts the shipped value and fails on a disagreement. Sweep: every MIX
  header field byte for byte, plus a real .MIX sample.
  Closes: GAP-5
  Parallelization: Wave 2 | Blocked by: 2, 3, 8, 9 | Blocks: 34
  References: `TIBERIANDAWN/MIXFILE.CPP` (the shipped twin); `rust/cnc_mixfile/` (the RA
  crate whose recipe is reused - read its `src/lib.rs` docstring, `tools/prepare_*.py`,
  `tools/patch_*.py`); `tools/regen_*.sh` (the eight-step template);
  `rust/cnc_mixfile/tests/parity.rs` (the expectations to re-derive, not copy)
  Recommended task executor category: unspecified-high - a full module migration on a
  proven recipe
  Acceptance criteria: both halves exist (`cpp/harness/mixfile_td_diff.cpp` and
  `rust/cnc_mixfile_td/tests/parity.rs`); all five contracts green with the new suite's
  `all ok: N checks, 0 failures` line and `reproduce_all.sh` reporting `covered: N of N`;
  the twin's constants asserted equal to the shipped values in
  `tools/patch_mixfile_td_output.py`
  QA scenarios: happy - the sweep passes and the harness's case count matches the
  planned one. failure - injecting a wrong constant into the stub makes
  `tools/patch_mixfile_td_output.py` exit non-zero naming it, proving the assertion holds.
  Evidence: `.omo/evidence/task-17-migrate-remaining-units.md`
  Commit: Y | feat(rust): migrate the MIXFILE twin as cnc_mixfile_td
- [x] 18. Migrate the Red Alert copy of `ipx95` (the TD twin is already migrated)
  What to do / Must NOT do: THE PER-MODULE RECIPE, with these deltas: measure
  `REDALERT/IPX95.CPP` (own live lines: the RA copy of a unit whose TD twin is already
  migrated as `cnc_ipx95`; the RA copy preprocesses to 0 own lines under one flag set
  and 55 under the other - figures no checked-in artifact carries, and the measured
  value is authoritative); extraction `cpp/extracted/ipx95_ra/`; crate
  `rust/cnc_ipx95_ra/`; harness `cpp/harness/ipx95_ra_diff.cpp`; regen
  `tools/regen_ipx95_ra.sh`. The twin's constants and the source of its risk: **this is
  the twin whose RA copy may have no code at all** - the measurement step (recipe step
  1) decides, and a rejection is a completed todo.
  **The twin's real hazard is its constants** - `cnc_intro_td` exists as a separate
  crate precisely because `HOUSE_GOOD` is 0 there and 8 in Red Alert, and a constant
  carried over assigns a different house and a different scenario slot. Must NOT assume
  the RA crate's constants, and must NOT suppress a constant that disagrees - the
  post-pass asserts the shipped value and fails on a disagreement. Sweep: if live: the
  fifteen constant-returning functions, constant for constant.
  Closes: GAP-5
  Parallelization: Wave 2 | Blocked by: 2, 3, 8, 9 | Blocks: 34
  References: `REDALERT/IPX95.CPP` (the shipped twin); `rust/cnc_ipx95/` (**the TD
  crate**: `tools/prepare_ipx95.py:4` and `tools/regen_ipx95.sh` both show its
  extraction is `TIBERIANDAWN/IPX95.CPP`, so the recipe is reused from the TD side and
  the unit this todo delivers is the RA copy) - read its `src/lib.rs` docstring,
  `tools/prepare_*.py`, `tools/patch_*.py`); `tools/regen_*.sh` (the eight-step
  template); `rust/cnc_ipx95/tests/parity.rs` (the expectations to re-derive, not copy)
  Recommended task executor category: unspecified-low - the RA copy may have no code;
  the measurement decides
  Acceptance criteria: both halves exist (`cpp/harness/ipx95_ra_diff.cpp` and
  `rust/cnc_ipx95_ra/tests/parity.rs`); all five contracts green with the new suite's
  `all ok: N checks, 0 failures` line and `reproduce_all.sh` reporting `covered: N of N`;
  the twin's constants asserted equal to the shipped values in
  `tools/patch_ipx95_ra_output.py`
  QA scenarios: happy - the sweep passes and the harness's case count matches the
  planned one. failure - injecting a wrong constant into the stub makes
  `tools/patch_ipx95_ra_output.py` exit non-zero naming it, proving the assertion holds.
  Evidence: `.omo/evidence/task-18-migrate-remaining-units.md`
  Commit: Y | feat(rust): migrate the ipx95 (RA copy) twin as cnc_ipx95_ra
## Final verification wave
> Runs in parallel after ALL todos. ALL must APPROVE. Surface results and wait for the user's explicit okay before declaring complete.

- [x] F1. Plan compliance audit
  What to do / Must NOT do: Verify the delivered tree against this plan, row by row:
  (a) every `- [ ] N.` row is either closed with its Evidence path present or carries a
  recorded rejection with its counts; (b) every migrated crate has a
  `cpp/harness/<m>_diff.cpp`, a `tools/regen_<m>.sh`, a `tools/prepare_<m>.py`, a
  `tools/patch_<m>_output.py`, `tests/parity.rs` and `generated/<m>.raw.rs`, and its
  name appears on `rust/Cargo.toml`'s `members` line (`grep -c "<name>" rust/Cargo.toml`
  returns 1 for every new crate - an unregistered crate is skipped by `cargo test
  --workspace` while every other check stays green);
  (c) `python3 tools/gen_todo.py` exits 0; (d) `tools/reproduce_all.sh` reports
  `covered: N of N` with 0 differs and 0 failed; (e) no vendor file was edited except
  the deleted `REDALERT/ft.cpp` and the pre-existing `REDALERT/FTIMER.H` CRLF artifact
  todo 7 records, proven by md5 against the pristine tree. Report any
  row closed without its evidence as a FAIL, never as a pass.
  Acceptance: the five assertions above all hold, and the count of closed rows equals
  the count of rows whose Evidence file exists.
  QA: happy - all assertions hold. failure - deleting one Evidence file makes this
  audit FAIL naming it, proving the audit reads artifacts and not summaries.
  Evidence: `.omo/evidence/F1-migrate-remaining-units.md`

- [x] F2. Code quality review
  What to do / Must NOT do: Review every new `src/generated.rs`, `src/lib.rs`,
  `tools/prepare_*.py`, `tools/patch_*.py` and `cpp/harness/*_diff.cpp` for: dead
  assertions (the repo already has three - `prepare_door.py:144-146`,
  `prepare_fly.py:129-135`, `patch_fly_output.py:138-141` - and this plan must not add
  a fourth); no-op replacements (`patch_coord_output.py:322-324` is the existing
  example); a `replace(x, x)` anywhere; and every assertion actually reachable. Also
  check that no new file hand-writes a count the generator owns.
  Acceptance: zero dead assertions and zero no-op replacements in the new files, and
  every one of the four pre-existing defects named above is *recorded* as out of scope
  with a reason - reviewed and recorded, never fixed, because they are the previous
  turn's work and not this plan's and no IS row requires repairing them.
  QA: happy - the review finds none in new code. failure - an injected
  `if cond: pass` placeholder is found and named, proving the review runs.
  Evidence: `.omo/evidence/F2-migrate-remaining-units.md`

- [x] F3. Real manual QA
  What to do / Must NOT do: Run, from a clean shell, the exact five contract commands
  and capture their output to a fresh log set. Confirm: `cargo build --release` exit
  0; `tools/reproduce_all.sh` prints `covered: N of N`, 0 differs, 0 failed; both
  `cargo test --workspace --tests` runs print 0 FAILED and a passed count greater than
  the pre-plan baseline recorded in `TODO.md`'s test-count and harness rows (read them
  before starting wave 2 and copy the two numbers into
  `.omo/evidence/F3-migrate-remaining-units.md`); `cpp/harness/run.sh` prints `N of N
  suites at 0` with 0 failure lines and a total check count greater than that baseline.
  Then re-run
  each new module's harness binary by hand and read its section markers.
  Acceptance: all five green with the counts monotonically increasing, and every new
  suite's `all ok` line present.
  QA: happy - all five green. failure - reverting one `generated.rs` makes
  `reproduce_all.sh` exit 1 - the failure path proving the contract is real.
  Evidence: `.omo/evidence/F3-migrate-remaining-units.md`

- [x] F4. Ideal-state fidelity
  What to do / Must NOT do: Check every IS row 1:1 against the delivered tree. IS-1:
  every todo names paths, commands, asserts and evidence - spot-check five todos cold
  and confirm a worker needs no interview. IS-2: every migrated module has both halves.
  IS-3: every new `tests/parity.rs` carries the "read off the shipped function, not
  guessed" header and pins a measured value that a first reading would have got wrong.
  IS-4: every doc count is generated or asserted. IS-5: no bare "428" remains. IS-6:
  the queue is in measured order and band 3 is out of it. IS-7: the band boundary is
  stated with its counts. IS-8: no vendor edit except the deleted probe, no stray
  artifact. IS-9: `reproduce_all.sh`'s coverage assertion is present and green. IS-10:
  the `WIN32` verdict and the flag set are both recorded. A shortfall on any row
  becomes a NEW `- [ ] N.` row, never a note.
  Acceptance: all ten rows hold, each with its evidence path.
  QA: happy - all ten hold. failure - IS-4 fails if a count is found typed by hand
  rather than generated - the failure path that keeps the honesty infrastructure real.
  Evidence: `.omo/evidence/F4-migrate-remaining-units.md`

## Commit strategy

**There is nothing to commit to, and the plan says so rather than pretending.**
The migration tree has no git repository: `git rev-parse --is-inside-work-tree`
fails at the repo root, `ls -a` shows no `.git`, and the only `.git` under the
workspace is `CnC_Remastered_Collection/.git` — an independent clone of
`electronicarts/CnC_Remastered_Collection` covering only the vendored EA source,
which the Must-NOT-have puts out of scope. `TODO.md`, `docs/`, `rust/` and
`tools/` at the top level are unversioned.

So **the `Commit:` lines on the 36 todos are a deferred intent, not an action**,
and the audit record is the evidence file plus the five contracts. Two rules:

* **A todo's `Commit:` line is real only if a repo exists when that todo runs.**
  If it does not, the todo closes on its evidence path alone and the commit type
  is recorded for whoever initialises the repo later. The per-todo types stay as
  written (`docs` for the wave-1 infrastructure and the boundary, `tools` for the
  generator and measurement landings, `chore` for the cleanup, `feat` for each
  module migration) so the history is describable before it exists.
* **The git-decision todo 36 sits in wave 1** — it either
  initialises a git repository in the migration tree with an initial commit of
  the current state, or records that the owner declined, in which case every
  later `Commit:` line stays deferred. This is a wave-1 gate rather than an
  assumption, because 34 of 36 todos carry `Commit: Y` and an executor cannot
  satisfy an unmeetable criterion.

**A todo that would need to commit inside `CnC_Remastered_Collection/` is out of
scope by construction** (the Must-NOT-have), so no plan todo ever writes to the
vendor repo — and todo 7's fallback reads that repo's `git status` instead of
relying on a Steam install.

## Success criteria
> One row per IS row. The plan is complete only when every IS row has a delivering todo and a proving QA scenario; F4 checks the delivered behavior against these rows 1:1, and a shortfall becomes new `- [ ] N.` rows, never a note.
| IS | Delivering todo(s) | Proving QA scenario | Evidence |
| --- | --- | --- | --- |
| IS-1 | all 36 | F1 spot-checks five todos cold and confirms a worker needs no interview | `.omo/evidence/F1-migrate-remaining-units.md` |
| IS-2 | 10-32 and THE PER-MODULE RECIPE's step 10 | F1 asserts every crate has both halves; F3 re-runs every new harness binary by hand | `.omo/evidence/F1-migrate-remaining-units.md` |
| IS-3 | 10-32 and THE PER-MODULE RECIPE | F4 spot-checks every new `tests/parity.rs` for the "read off, not guessed" header and a pinned value a first reading would have got wrong | `.omo/evidence/F4-migrate-remaining-units.md` |
| IS-4 | 2, 3, 4 | F4 finds no hand-written count; F1 asserts `gen_todo.py` exits 0 | `.omo/evidence/F4-migrate-remaining-units.md` |
| IS-5 | 5 | `grep -c "of the 428"` across the three docs returns 0 | `.omo/evidence/task-5-migrate-remaining-units.md` |
| IS-6 | 1, 6 | a grep for `turret` in the queue section returns nothing and in the band-3 section returns it | `.omo/evidence/task-6-migrate-remaining-units.md` |
| IS-7 | 34, 35 | the band-3 paragraph names five units with counts, and the two non-migration routes | `.omo/evidence/task-35-migrate-remaining-units.md` |
| IS-8 | 7 | `find` for `*.o` returns nothing and every touched vendor file md5-matches pristine | `.omo/evidence/task-7-migrate-remaining-units.md` |
| IS-9 | 8 and the reproduce contract | F3 re-runs `tools/reproduce_all.sh` and reads `covered: N of N` | `.omo/evidence/F3-migrate-remaining-units.md` |
| IS-10 | 1, 2 | the `WIN32` verdict sentence and the flag set are both recorded, with a re-runnable command | `.omo/evidence/task-1-migrate-remaining-units.md` |

## Session continuation status (2026-12-09 — recovery + parallel wave)

> Hand-written narrative; not generated. Counts are from the working tree, not
> the committed `TODO.md`. Update this section as waves land.

### Environment (restored this session)
- Shadow trees rebuilt: `/tmp/opencode/cnc/ra` (628 files) + `/tmp/opencode/cnc/td` (411 files) via `tools/prepare_source.py`.
- Translator cpp2rust @ d803636a rebuilt to `/var/tmp/cpp2rust-src/build/cpp2rust/cpp2rust`; `/tmp/opencode/cpp2rust` is a symlink to it. Regen scripts honour `CPP2RUST=...`.
- `tools/measure_units.py --validate` green (all 5 published counts reproduce).

### Binding workspace rules (confirmed this session)
1. **Vendor tree read-only.** `CnC_Remastered_Collection/` is never semantically edited. (`REDALERT/FTIMER.H` shows a line-ending-only diff — DOS→Unix, zero semantic change — revert pending.)
2. **Rust modules land in `rust/cnc_<name>/`** (the workspace). `/tmp` holds only regenerable scratch: the shadow tree and compiled harness binaries (`/tmp/cnc_*_diff`). Nothing deliverable lives only in /tmp.
3. **The only C++ the pipeline produces is scaffolding + tests, never game logic:**
   - `cpp/extracted/<unit>/` — a copy of the vendor module + its header closure + a minimal de-virtualised `<unit>stub.h` (mechanical, reproducible via `regen_*.sh`).
   - `cpp/harness/<unit>_diff.cpp` — the differential test harness (proof the Rust matches the original C++ bit-for-bit).
4. **`rust/Cargo.toml` `members` is single-owner (the orchestrator).** Workers never edit it and never add a `[workspace]` table (that blocks later membership). A worker whose crate's `Cargo.toml` now exists messages the orchestrator the crate name; the orchestrator adds it to `members`.

### Wave state (in flight)
- 13 batch-4 orphan crates wired into `members` + `run.sh` and verified green: combat, combat_td, expand_td, gamedlg_td, help, help_td, jshell_td, mapsel, slider, slider_td, visudlg, visudlg_td, wspudp.
- 6 in-flight crates being completed to the full recipe: ccmpath, interpal_td, palettec, power_td, sounddlg, sounddlg_td.
- Next batch (10 units, parallel): packet_td, field_td, link_td (done), edit, edit_td, connect_td, scroll_td, cheklist, confdlg_td, credits.
- Still to come: integration (full `run.sh` + `reproduce_all.sh` + `gen_todo.py`, then commit), then the deeper object-model units (TODO.md band-3 / `function.h` bucket) — measured, not yet queued.
