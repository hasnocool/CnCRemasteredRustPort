# C++ → Rust feasibility probe: CnC Remastered

Date: 2026-12-03
Tool under test: [Cpp2Rust/cpp2rust](https://github.com/Cpp2Rust/cpp2rust) `d803636`
(commit dated 2026-12-03), built with clang 23.1.5.

This note records what was actually run, not what the README claims.

---

## 1. Summary

| Question | Answer |
|---|---|
| Can clang 23 parse the game? | **Yes** — 156/161 Tiberian Dawn TUs (96.9%) after mechanical prep |
| Does cpp2rust run on a real TU? | **Yes** — `abstract.cpp` produced ~283 KB of Rust |
| Is the output usable as-is? | **No** — the object model is outside the supported subset |
| Is Cpp2Rust still the right engine? | It is the best available, but it cannot translate this codebase without extension |

The parse result is the good news: the source is not the obstacle. The decisive
issue is the **class model**. cpp2rust supports only two shapes: plain structs,
and single inheritance from a **pure-virtual** base (the base becomes a trait).
C&C is built almost entirely out of the shape in between — concrete base classes
with data members, non-virtual methods, and inline virtual bodies.

The upstream docs say it outright (`docs/src/codegen/types/classes.md`):

> Only the first base class is considered, and only virtual methods go through
> the trait; **bases with data members or non-virtual methods, and multiple
> inheritance, are outside the supported subset.**

Empirically, base fields and methods are dropped, and root-class inline virtual
methods are dropped. Details and minimal repro: `docs/repro-class-model/`.

---

## 2. What was needed just to parse

None of these are C++ semantic problems; they are Windows/MSVC assumptions:

| Issue | Occurrences | Fix (automated in `prepare_source.py`) |
|---|---|---|
| Lowercase `#include` on a case-sensitive FS | 23 in TD, 145 in RA | mirror tree with lowercase paths + rewrite include strings |
| DOS EOF byte `0x1A` at end of file | 14 in TD, 18 in RA | strip byte |
| Project `DDE.H` shadows MinGW `<dde.h>` | 2 files | rename to `proj_dde.h` |
| MSVC two-phase lookup in `vector.h` | 1 file | `this->` qualification |
| `static const int COUNT = COUNT;` | 1 file | rename template parameter |
| MSVC `min`/`max` macros | 7 TUs | define on the command line |
| `<WINDOWS.H>` uppercase angle include | 1 TU | case-insensitive system include match |

Working clang flags:

```
--target=i686-w64-windows-gnu -std=gnu++14
-fms-extensions -fdelayed-template-parsing -w
-DTRUE_FALSE_DEFINED -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -D<GAME>_EXPORTS
-D'min(a,b)=((a)<(b)?(a):(b))' -D'max(a,b)=((a)>(b)?(a):(b))'
-isystem <tree>/win32lib -isystem <mingw>/usr/i686-w64-mingw32/include
```

`win32lib` must be on the **system** include path, and the project root must
**not** be added with `-I`. Otherwise `<mouse.h>` resolves to the game's
`mouse.h` instead of the platform one, and the header cycle
`function.h → wwlib32.h → … → function.h` breaks parsing.

---

## 3. Parse results

```
TIBERIANDAWN: 156/161 TUs parse (96.9%), 5 errors
REDALERT:      76/275 TUs parse (27.6%), 199 errors
```

Red Alert's number is misleading: **187 of the 199 failures are the same missing
header**, `<new>`, because the MinGW *headers* package does not ship libstdc++.
That is a toolchain gap, not a source problem. The five Tiberian Dawn failures
are all MSVC permissiveness:

- `Load_Alloc_Data` overload resolution (2 TUs)
- forward-declared enum (`dllinterface.cpp`)
- protected member access (`miscasm.cpp`)
- missing `pthread_time.h` (MinGW packaging)

None require design changes.

---

## 4. cpp2rust on real code

Command (via `compile_commands.json`, with the flags above):

```
cpp2rust --dir=<dir-with-compile_commands.json> -o abstract.rs
```

Result: ~306 KB (refcount model) / ~283 KB (unsafe model) of Rust from a 7.7 KB
source file.

### 4.1 System headers are skipped — use that

cpp2rust already checks `isInSystemHeader`. The DirectDraw types in the first
run came from the **project's** `win32lib/DDRAW.H`, not from MinGW. Moving
`win32lib` from `-I` to `-isystem`:

| | `-I win32lib` | `-isystem win32lib` |
|---|---:|---:|
| Output size | 397,641 B | **306,078 B** |
| `_DDCAPS` / `IDirectDrawSurface` in output | many | **0** |
| Parse errors | 0 | 0 |

So the platform layer can be excluded with build flags; a hand-written Win32
shim is not required for translation. (A shim is still needed later if you want
Rust to *replace* that layer.)

### 4.2 Blocker A — the class model is unsupported

Two shapes translate correctly:

| C++ shape | Generated Rust | |
|---|---|---|
| plain struct / class, no inheritance | `struct A { … }` + `impl A` | ✅ |
| class deriving from a **pure-virtual** base | `unsafe trait I` + `struct C {}` + `impl I for C` | ✅ |
| concrete base **with data** | `struct B { derived fields only }` — base fields/methods gone | ❌ |
| concrete base with an inline virtual body | `impl A for B` where `A` is a struct — invalid Rust | ❌ |
| root class with inline virtual methods | methods dropped entirely | ❌ |
| multiple inheritance | only the first base is considered | ❌ |

Minimal repro (`docs/repro-class-model/`):

```cpp
class Base { public: int base_field; void Base_Method(); };
class Derived : public Base { public: int derived_field; };

class Root { public: int x;
    virtual int Center(void) const { return x; }
    virtual void AI(void) {} };
```

becomes

```rust
pub struct Derived { pub derived_field : i32 }   // no base_field, no Base_Method
pub struct Root { pub x : i32 }                  // no Center, no AI
```

This is not a receiver-formatting bug. In a real 283 KB translation of
`abstract.cpp`, `AbstractClass::AI`, `Center_Coord` and `Can_Enter_Cell` are
absent, while `impl AbstractClass for TeamClass` is emitted even though
`AbstractClass` is a struct.

Scale in Tiberian Dawn alone:

- **94** `class X : public Y` declarations, nearly all from concrete bases with
  data (`FootClass : TechnoClass`, `TechnoClass : ObjectClass`,
  `ObjectClass : AbstractClass`, …).
- **133** `virtual … { … }` inline bodies in headers.
- **1,132** virtual declarations.

The tool has an abandoned patch that adds concrete-base embedding:
[PR #348](https://github.com/Cpp2Rust/cpp2rust/pull/348) (47 files, tests for
chains/diamonds/destructors). It was **closed unmerged**, and its own description
still lists *"virtual methods that have an implementation in the base class"* as
unsupported.

Consequence: translating the OO layer as-is produces code that cannot compile.
The options are to (a) finish the C++ object model in cpp2rust (concrete-base
embedding *and* virtual-with-base-body), (b) mechanically refactor the hierarchy
into composition + pure interfaces before translating, or (c) keep that layer in
C++ behind `cxx`/`crubit`. Only (c) is a bounded migration; (a) is compiler
engineering and (b) is a whole-codebase semantic rewrite.

### 4.3 Blocker B — host-dependent integer widths

`unsigned long` maps to `u64` regardless of target, while offsets are computed
for the requested target. Minimal reproduction:

```cpp
struct S { unsigned long a; unsigned char b; };
```

| Target | cpp2rust output |
|---|---|
| `i686-w64-windows-gnu` | `#[byte_size(8)] { #[offset(0)] a: u64, #[offset(4)] b: u8 }` — **fields overlap** |
| native x86_64 | `#[byte_size(16)] { #[offset(0)] a: u64, #[offset(8)] b: u8 }` |

Fix: translate natively, and normalise `long`/`unsigned long` to
`int32_t`/`uint32_t` first. Verified: `uint32_t` → `u32`, offset 0, size 8.
Size of the job: 1,474 occurrences in Tiberian Dawn, 1,958 in Red Alert.

### 4.4 Blocker C — unsupported constructs (lowerable)

Independently of the class model, the PLDI 2026 paper's exclusion list still
applies: `union`, `volatile`, `goto`, bitfields, exceptions, `dynamic_cast`,
`const_cast`.

| Construct | Count | Files |
|---|---:|---:|
| Bitfields | 926 | 186 |
| `union` | 120 | 47 |
| `volatile` | 24 | — |
| `goto` | 51 | — |

Unlike the class model, these are mechanical pre-pass material: bitfields →
explicit masks/accessors; unions → `#[repr(C)]` unions; `goto` → loops;
`volatile` → atomics. They are tractable once the object-model question is
settled.

**Bitfields are the dangerous one.** cpp2rust does not reject them; it emits
each bitfield as a full-width field, silently changing the layout. In the first
hybrid slice (`REDALERT/BASE64.CPP`, 433 lines) this turned a 4-byte union into
20 bytes and the translation **segfaulted** on the first call, while compiling
cleanly. The pre-pass must rewrite bitfields to shifts/masks *before*
translation. Details: `docs/hybrid-migration.md`.

### 4.5 Operational note

When `rustfmt` fails, cpp2rust leaves the previous output in place, which is
confusing. A no-op `rustfmt` on `PATH` lets you inspect the raw translation.

#### Implementation status (2026-12-10)

Shared-pipeline fixes for the blockers above have landed. Per-module
workarounds that remain necessary are noted explicitly; nothing below
rewrites the analysis in §4.1–§4.5.

- **§4.1 (`-isystem`): already shared, no change needed.** The
  `-isystem` include handling is shared across `tools/prepare_*.py`,
  `tools/regen_*.sh`, `cpp/harness/run.sh`, and `cpp/win32shim`.
- **§4.2 (class model): multi-level fixpoint hoist in
  `tools/normalize_cpp2rust.py`.** Hoisting now iterates to a fixpoint
  over ordered pairs, fails loud on diamond conflicts and missing bases,
  and caps cycles. Dropped virtuals emit a non-failing stderr warning.
  Inline virtual body recovery remains out of scope for the shared
  pipeline (per-module `APPENDIX` stays), and cpp2rust PR#348 was not
  ported. Per-module patch re-hoists are retained.
- **§4.3 (integer widths): `tools/cnc_long.py` `pin_long` helper.**
  `pin_long` preserves `long long`, is comment/string-safe, injects a
  `typedef` plus `static_assert`, and fails loud on bare `long`.
  Adoption: new prepares use it; the existing 20 `cnc_long` prepares are
  unchanged. No blanket normalize conversion was applied, as that would
  corrupt genuine `__int64`.
- **§4.4 (unsupported constructs): `tools/check_constructs.py` guard.**
  The guard uses the bitfield regex from `tools/categorize_modules.py:92`,
  scans for `volatile`, supports an allowlist with a stated reason, and
  fails loud on unlisted constructs. Generic bitfield lowering remains
  out of scope for the shared pipeline (per-module patch packing stays).
  Unions: normalize ensures `#[repr(C)]`. Goto was already shared
  (`strip_goto_block` plus the `cnc_support` `goto!` macro).
- **§4.5 (operational): `tools/run_cpp2rust.sh` wrapper.** The wrapper is
  argv-transparent, removes stale output and asserts mtime/non-empty
  output, runs a rustfmt-on-copy check, and probes candidates for the
  real binary. It is adopted as the default in all 457
  `tools/regen_*.sh` scripts. `CPP2RUST=<path>` remains the documented
  user-path bypass.

**Verification:** a regen-diff sweep over 50 hoist modules found 44
unaffected, `building`/`foot` gained fields, `gauge` showed whitespace-only
changes across three modules, and a pre-existing `loaddlg` patch bug was
fixed. Regenerated outputs were kept for `building`, `foot`, `gauge`,
`gauge_td`, and `slider_td`; tests and harnesses pass.

---

## 5. Recommendation

There is no programmatic converter today that translates this codebase as-is.
cpp2rust is the best candidate (clang AST, whole-program, MIT, active), but its
supported subset excludes the thing this game is made of: data-carrying
inheritance with virtual methods.

Three paths, in order of realism:

### A. Hybrid migration (recommended)

Keep the existing C++ game compiled as the engine and as the differential-testing
oracle. Move well-bounded subsystems to Rust behind `cxx`/`crubit`:

1. platform layer — window, input, DirectDraw/DirectSound/DPlay replacement;
2. asset pipeline — MIX/INI/PCX/SHP/VQA parsers, already pure functions;
3. networking and serialization;
4. then leaf gameplay modules that do not cross the OO boundary.

This is incremental, testable at every step, and does not depend on an unproven
translator. It is how most real C++→Rust migrations are done.

The first slices are complete. `REDALERT/BASE64.CPP` was translated by cpp2rust
into a dependency-free Rust crate and verified against the original C++ with a
differential harness (**434 checks, 0 failures**). `REDALERT/CRC.CPP` followed,
which required pinning 32-bit `long`, replacing unaligned loads with
`read_unaligned`, and using wrapping arithmetic (**132,660 checks, 0
failures**). The pipeline, the pre-passes, and the next modules are in
`docs/hybrid-migration.md`.

### B. Extend cpp2rust (only if full translation is mandatory)

Revive and finish [PR #348](https://github.com/Cpp2Rust/cpp2rust/pull/348), then
add virtual-method-in-base support, then the mechanical pre-passes (`long`,
bitfields, unions, `goto`). This is a compiler-engineering project measured in
months, with no guarantee of correct semantics; budget a maintainer relationship
with the cpp2rust authors. It is the only route to a fully programmatic
translation of the whole 600k LOC.

### C. Mechanical pre-refactor (not recommended)

Rewrite every concrete base into composition + pure interface so the code fits
cpp2rust's subset, then translate. At 94 hierarchies and 1,132 virtual
declarations this is a larger, riskier change than path B, and it destroys the
original as an oracle.

### If path A or B is chosen

- Keep platform headers on `-isystem` so they are not translated (verified:
  output 397,641 → 306,078 bytes, DirectDraw types gone).
- Translate natively; normalise `long`/`unsigned long` → `int32_t`/`uint32_t`
  first (1,474 sites in TD, 1,958 in RA).
- Hand-port the 27 `.ASM` files (17,849 lines); replace rendering/audio/input
  with Rust crates.
- Differential-test each module against the original DLL before switching it on.

Tiberian Dawn is the better pilot: 96.9% parse rate, smaller, shared architecture.

---

## 6. Reproduce

```bash
# 1. MinGW headers (no root needed on Arch)
curl -L -o mingw.pkg \
  https://geo.mirror.pkgbuild.com/extra/os/x86_64/mingw-w64-headers-14.0.0-1-any.pkg.tar.zst
mkdir -p mingw && tar --zstd -xf mingw.pkg -C mingw

# 2. Prepare a shadow tree and measure parseability
python3 tools/prepare_source.py --game TIBERIANDAWN --out /tmp/cnc/td --mingw ./mingw
python3 tools/sweep_clang.py --tree /tmp/cnc/td --mingw ./mingw --game TIBERIANDAWN

# 3. Build cpp2rust (requires cmake, ninja, rustup; clang++ must link libstdc++)
git clone https://github.com/Cpp2Rust/cpp2rust
cmake -GNinja -S cpp2rust -B cpp2rust/build -DCMAKE_CXX_COMPILER=clang++
ninja -C cpp2rust/build

# 4. Class-model repro (the decisive test)
cd docs/repro-class-model
cpp2rust --model=unsafe --dir=. -o /tmp/class_model.rs
grep -E 'pub struct|unsafe trait|impl .* for' /tmp/class_model.rs
```

Environment used: clang 23.1.5, CMake 3.31.6, Ninja 1.12.1, rustup stable
1.100.0 + nightly-2026-11-11.
