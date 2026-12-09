# Task 11 Evidence: Migrate the Tiberian Dawn twin of `DOOR`

## Summary

Migrated `TIBERIANDAWN/DOOR.CPP` as `rust/cnc_door_td`, following THE PER-MODULE
RECIPE. Both halves exist: `cpp/harness/door_td_diff.cpp` and
`rust/cnc_door_td/tests/parity.rs`. Crate, harness, tools and extraction are all
committed; the `cpp/harness/run.sh` entry is recorded below for the wave-tail
pass and **not applied**.

## Measurement (recipe step 1)

Tool: `python3 tools/measure_units.py TIBERIANDAWN/DOOR.CPP` (the authoritative
protocol; the plan's quoted 63 is provisional).

| figure | value |
| --- | --- |
| **own live lines (authoritative)** | **63** (the provisional 63 agrees) |
| `*Class` set | `['DoorClass']` |
| umbrella-stripped expansion (NOT own lines) | 63 |
| full expansion, umbrella on (NOT own lines) | 12564 |

The non-empty class set is the unit's **own** subject, not an external-class
wall. This exact measurement is what the already-migrated Red Alert twin
`rust/cnc_door` reports (`REDALERT/DOOR.CPP`: 63 own live lines,
`classes: ['DoorClass']`), and the two TD sibling twins measured the same way
(`TIBERIANDAWN/FACING.CPP`: 40, `['FacingClass']`;
`TIBERIANDAWN/FLASHER.CPP`: 31, `['FlasherClass']`). A `*Class` only counts as a
wall when it is a class the unit reaches but does not define; here the unit *is*
`DoorClass`, and the extraction compiles it as such. Proceeded on that basis.

## The twin's real delta: the stage clock is bytes, not `CDTimerClass`

The plan's parenthetical (`StageClass`, `CDTimerClass<FrameTimerClass>`,
`FTIMER.H`) describes the **Red Alert** closure. Re-derived from the shipped TD
headers:

* `TIBERIANDAWN/STAGE.H` carries `unsigned short Stage`, `unsigned char
  StageTimer`, `unsigned char Rate`, and `Graphic_Logic()` decrements
  `StageTimer` once per frame.
* It does **not** instantiate `CDTimerClass<FrameTimerClass>`, so
  `FrameTimerClass`, the `extern long Frame` global, `NoInitClass` and
  `<conio.h>` are not in this closure.
* `TIBERIANDAWN/FTIMER.H` is 88 lines and declares only
  `TCountDownTimerClass`, with direct (non-template) member access. There is no
  dependent-base member use. Re-applying `prepare_door.py`'s 16
  `QUALIFIED_SITES` against it: **0 of 16 line numbers are in range, 0 lines
  rewritten**, and the prepared extraction compiles with **0 errors**.

| record | pre-repair errors | post-repair errors |
| --- | --- | --- |
| Red Alert (`prepare_door.py` record, plan) | 19 | 0 (16 sites) |
| **Tiberian Dawn (measured here)** | **0** | **0** (0 of 16 sites in range) |

Consequence recorded as a deviation: the TD closure has **no `doorstub.cpp`**.
Nothing in `STAGE.H` carries behaviour outside the header, so there is no
`Frame` storage and no timer body to spell. `doorstub.h` includes `stage.h` and
nothing else; `prepare_door_td.py` asserts exactly that.

Widths in the closure: `unsigned short` (2) and `unsigned char` (1) are the only
non-`int` widths; no `long`, `unsigned long`, `__int64`, `COORDINATE` or `CELL`
appears, so there is nothing further to pin. The absence of the RA timer
spellings is itself asserted by the pre-pass and the post-pass.

## Files delivered

### Extraction (`cpp/extracted/door_td/`)
* `door.cpp` — shipped TD `DOOR.CPP`, `#include "function.h"` routed at
  `door.h` + `doorstub.h`.
* `door.h` — shipped TD `DOOR.H`, stub include inserted after `#ifndef DOOR_H`.
* `stage.h` — shipped TD `STAGE.H`, verbatim (the closure header).
* `doorstub.h` — exactly the closure: `#include "stage.h"`. No stub `.cpp`.

### Tools
* `tools/prepare_door_td.py` — routes the umbrella; re-measures the TD
  `FTIMER.H` against the 16 RA `QUALIFIED_SITES` (asserts none is in range and
  none rewrites); asserts no RA timer spelling survives; asserts the stub
  includes exactly `stage.h`; asserts all five module members and five stage
  members survive; asserts **0 compile errors** under the
  `compile_commands.json` flags. Idempotent by guarded rewrites and post-state
  assertions.
* `tools/patch_door_td_output.py` — asserts the shipped TD constants **before**
  rewriting: state values 0..3, `Stage: u16`, `StageTimer: u8`, `Rate: u8`,
  `Stages: u8`, `Set_Rate(rate: u8)`; every member once; no RA timer spelling.
  Publishes fields and restores the two dropped default constructors
  (`StageClass::construct_0`, `DoorClass::construct_0`).
* `tools/regen_door_td.sh` — the eight stages: prepare -> write
  `compile_commands.json` -> `rm -f door.raw.rs` -> `cpp2rust --model=unsafe
  --dir=. -o door.raw.rs` -> normalize -> patch -> copy both -> cleanup.

### Crate (`rust/cnc_door_td/`)
* `Cargo.toml` — reused the scaffold (already registered in `rust/Cargo.toml`
  members; path dep on `cnc_support`).
* `src/lib.rs` — safe `Door` wrapper plus `#[no_mangle] pub unsafe extern "C"`
  ABI. Note: the TD `Is_Door_*` accessors are **non-const** in `DOOR.H`, so the
  wrapper and ABI take mutable pointers for those four; a const signature does
  not compile.
* `src/generated.rs`, `generated/door.raw.rs` — checked in by the regen script.
* `tests/parity.rs` — 16 tests. Header states the expectations are read off the
  shipped function, not guessed. Pins the values a first reading gets wrong:
  `Stages = stages-1`; one stage lands open showing **frame -1**; the rate-1
  climb/descent `[1,2,3,3]` / `[2,1,0,0,0]`; `Close_Door` re-arms the byte
  countdown; and the TD width truncations (`Open_Door(256,5)` never advances,
  `Open_Door(1,258)` stores `Stages == 1`).

### Harness (`cpp/harness/door_td_diff.cpp`)
* `#define private public` around the shipped `door.h`; plain `extern "C"` ABI
  matching the Rust side; `check`/`check_eq` with one monotonic `index`;
  structurally identical `c_side`/`rust_side` `Snapshot` (frame, stage, rate,
  stages, four state flags, redraw); every recorded value compared on both
  sides; trailer and exit status per the contract.
* `StageTimer` is not in the Snapshot: TD's `StageClass` has no `private:`
  access label (class members default private), so `#define private public`
  cannot reach it and the shipped header is not edited. The timer is covered by
  `tests/parity.rs` (`stage_timer()`), and its effect is covered frame-by-frame
  by the harness through the stage/rate/frame columns.
* Sweep: rate 0..5 x stages 0..8 x frames-open 0..16, then close from every one
  of those states and run 17 more frames — every frame compared on both sides —
  plus explicit quirks and width cases.

## Commands and results (exact)

```
$ python3 tools/measure_units.py TIBERIANDAWN/DOOR.CPP
TIBERIANDAWN/DOOR.CPP: 63 own live lines; classes: ['DoorClass']
  umbrella-stripped expansion (NOT own lines): 63
  full expansion, umbrella on (NOT own lines): 12564

$ python3 tools/prepare_door_td.py   # run twice (idempotent)
prepare_door_td: function.h routed at the closure stub; the FTIMER.H
dependent-base defect re-measured against TD: 88 line file, 0 of 16 sites in
range, 0 rewritten, 0 compile errors (Red Alert's record is 19-to-0)
(first=0, second=0)

$ tools/regen_door_td.sh   # run twice
prepare_door_td: ... 0 of 16 sites in range, 0 rewritten, 0 compile errors ...
door.raw.rs -> /tmp/cnc_door_td.1.rs (6031 bytes)
patch_door_td_output: 7075 bytes written to /tmp/cnc_door_td.2.rs
done
(run1=0, run2=0; md5 identical both runs)
0ca42d3fa070d69a1ad5dc63d2dda8e6  rust/cnc_door_td/src/generated.rs
3b6f738e13f51de54936a9c9c9f675a3  rust/cnc_door_td/generated/door.raw.rs

$ cd rust && cargo build --release -p cnc_door_td
Finished `release` profile [optimized] target(s) in 13.29s   (exit 0)

$ cargo test -p cnc_door_td
test result: ok. 1 passed; 0 failed      (lib unit test)
test result: ok. 16 passed; 0 failed     (tests/parity.rs)
(exit 0)

$ clang++ -std=c++14 -O2 -Wall -Wextra -Icpp/extracted/door_td \
    -isystem cpp/win32shim cpp/harness/door_td_diff.cpp \
    cpp/extracted/door_td/door.cpp rust/target/release/libcnc_door_td.a \
    -lpthread -ldl -lm -o /tmp/cnc_door_td_diff
(exit 0; the only warnings are the shipped source's three -Wswitch notes)

$ /tmp/cnc_door_td_diff
==> the four states, and a new door
==> every rate/stage pair, opening frame by frame
==> then closing, from wherever the door reached
==> the shipped quirks, pinned on both sides
==> the TD widths, where a Red Alert copy goes wrong
all ok: 208687 checks, 0 failures
(exit 0)

$ # failure probe 1: IS_OPENING changed 1 -> 2 in a copy of generated.rs
patch_door_td_output: anon_0_IS_OPENING is 2, the shipped Tiberian Dawn value is 1
(exit 1)

$ # failure probe 2: Stage changed u16 -> u32 in a copy of generated.rs
patch_door_td_output: StageClass::Stage is u32, the shipped Tiberian Dawn width is u16 (unsigned short)
(exit 1)
# probes ran on /tmp copies; the checked-in files were never modified.
```

## Deviations

1. **No `doorstub.cpp`.** The TD closure has no behaviour-bearing declaration:
   `STAGE.H`'s clock is three plain bytes and all methods are inline. The RA
   twin's `doorstub.cpp` exists for `Frame`'s storage, which this twin does not
   use.
2. **No `CDTimerClass`/`FrameTimerClass`/`Frame`/`NoInitClass`** in the closure.
   Asserted absent by `prepare_door_td.py` and
   `patch_door_td_output.py` rather than carried over from Red Alert.
3. **TD `FTIMER.H` has no dependent-base defect**: pre-repair count measured
   **0** (Red Alert's is 19); 0 of the 16 `QUALIFIED_SITES` are in range in the
   88-line TD file. Both numbers recorded above.
4. **Non-const `Is_Door_*` accessors.** `DOOR.H` declares them without `const`,
   unlike Red Alert; the wrapper safe methods and the four C ABI entry points
   take mutable pointers accordingly.
5. **`StageTimer` not in the C++ Snapshot** (see harness note): the shipped TD
   `StageClass` has no access label, so the usual `#define private public`
   manoeuvre cannot reach it and the header is not edited. The Rust test
   exercises `stage_timer()` directly; the harness compares its observable
   effect through stage/rate/frame on both sides.

## Wave-tail registration (recorded, NOT applied)

`rust/Cargo.toml` already carries `"cnc_door_td"` in its members array (scaffold
pass). The `cpp/harness/run.sh` entry to append:

```bash
echo "==> compiling DoorClass (Tiberian Dawn) differential harness"
bg_compile clang++ -std=c++14 -O2 -Wall -Wextra -Icpp/extracted/door_td -isystem cpp/win32shim cpp/harness/door_td_diff.cpp cpp/extracted/door_td/door.cpp rust/target/release/libcnc_door_td.a -lpthread -ldl -lm -o /tmp/cnc_door_td_diff
defer_run "==> running DoorClass (Tiberian Dawn)" /tmp/cnc_door_td_diff
```

`TODO.md`'s counts are regenerated by the wave-tail pass; not touched here.

`tools/reproduce_all.sh` was **not** run: it exercises every crate and the
shared `run.sh`, which at this moment carries other in-flight wave work; the
module-local reproduction (the two byte-identical regen runs above plus the
build/test/harness trio) is the evidence for this task. That is the wave-tail
pass's contract.

## Worktree note

`git status --porcelain` shows unrelated user/sibling edits (`README.md`,
`TODO.md`, `cpp/harness/run.sh`, `docs/hybrid-migration.md`, `rust/Cargo.lock`,
`rust/Cargo.toml`, `tools/gen_todo.py`, `src/`, `.omo/` and siblings'
extractions/crates). They were left untouched. This task's paths only:
`cpp/extracted/door_td/`, `cpp/harness/door_td_diff.cpp`, `rust/cnc_door_td/`,
`tools/{prepare,patch,regen}_door_td*`, and this evidence file.
