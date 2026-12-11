# Hybrid C++ → Rust migration

The object-model probe (`docs/translation-feasibility.md`) showed that cpp2rust
cannot translate CnC's concrete inheritance hierarchy. The hybrid plan keeps the
OO game core in C++ and moves **self-contained, inheritance-free modules** to
Rust. This document records the pipeline and the completed slices.

## Status

| Piece | State |
|---|---|
| `rust/` workspace (499 crates: `cnc_support` plus 389 migrated modules of the 428 denominator and 61 further migrated crates outside it, including `cnc_drive`, `cnc_foot`, `cnc_drive_td`, `cnc_foot_td`, `cnc_house`, `cnc_turret_td` and the `cnc_*_w32` family) | working |
| cpp2rust → standalone Rust (no `libcc2rs`) | working |
| C ABI boundary + C++ differential harness | working |
| Differential testing against real installed game assets | working |
| Base64 parity vs. original C++ | **872 checks, 0 failures** |
| CRC parity vs. original C++ semantics | **7,269,993 checks, 0 failures** |
| LCW parity vs. original C++ | **324 checks, 0 failures** |
| RandomClass parity vs. original C++ | **1,414 checks, 0 failures** |
| Fixed-point parity vs. original C++ | **294 checks, 0 failures** |
| SHA-1 parity vs. original C++ | **1,119 checks, 0 failures** |
| Rect parity vs. original C++ | **320 checks, 0 failures** |
| Blowfish parity vs. original C++ | **190 checks, 0 failures** |
| LCW (uncmp) parity vs. original C++ | **1,496 checks, 0 failures** |
| RGB/HSV parity vs. original C++ | **1,038 checks, 0 failures** |
| HSV→RGB parity vs. original C++ | **165,720 checks, 0 failures** |
| MP (big integers) parity vs. original C++ | **1,188 checks, 0 failures** (the 162 was a stale tally — superseded by measurement: building and running `cpp/harness/mp_diff.cpp` prints the trailer `1188 checks, 0 failures`) |
| DiffTable + IndexTable parity vs. original C++ | **2,854 checks, 0 failures** |
| Straw + Pipe chain parity vs. original C++ | **22 checks, 0 failures** |
| CRCStraw parity vs. original C++ | **83 checks, 0 failures** |
| CRCPipe parity vs. original C++ | **551 checks, 0 failures** |
| Base64Straw parity vs. original C++ | **83 checks, 0 failures** |
| Base64Pipe parity vs. original C++ | **938 checks, 0 failures** |
| BlowStraw parity vs. original C++ | **186 checks, 0 failures** |
| BlowPipe parity vs. original C++ | **337 checks, 0 failures** |
| LCWStraw round-trip vs. real decoder | **36 checks, 0 failures** |
| INIClass parity vs. original C++ | **214 checks, 0 failures** (every reader, real `.INI` bytes) |
| Buffer parity vs. original C++ | **153 checks, 0 failures** (allocation, ownership, copy, assignment) |
| Shape buffer parity vs. original C++ | **60 checks, 0 failures** (install, size, bytes, uninstall) |
| MixFileClass parity vs. original C++ | **1,005 checks, 0 failures** (both header formats, the index, the digest, the real `SETUP.MIX` files) |
| PacketClass parity vs. original C++ | **133 checks, 0 failures** (every data type, the wire form byte for byte, the parse, the getters) |
| ShapeButton (Tiberian Dawn) parity vs. original C++ | **560 checks, 0 failures** |
| Toggle (Red Alert) parity vs. original C++ | **335 checks, 0 failures** |
| Toggle (Tiberian Dawn) parity vs. original C++ | **362 checks, 0 failures** |
| ShapeButton (Red Alert) parity vs. original C++ | **310 checks, 0 failures** |
| CheckList (Tiberian Dawn) parity vs. original C++ | **395 checks, 0 failures** |
| Description dialog parity vs. original C++ | **2,793 checks, 0 failures** |
| TextLabel (Red Alert) parity vs. original C++ | **14,929 checks, 0 failures** |
| Rules (Tiberian Dawn) parity vs. original C++ | **169 checks, 0 failures** |
| Control (Tiberian Dawn) parity vs. original C++ | **301 checks, 0 failures** |
| Carry (Red Alert) parity vs. original C++ | **114,720 checks, 0 failures** |
| Control (Red Alert) parity vs. original C++ | **229 checks, 0 failures** |
| Credits (Tiberian Dawn) parity vs. original C++ | **16,804 checks, 0 failures** |
| Confirmation dialog parity vs. original C++ | **139,302 checks, 0 failures** |
| Bar (Red Alert) parity vs. original C++ | **1,189,097 checks, 0 failures** |
| CheckBox (Red Alert) parity vs. original C++ | **314 checks, 0 failures** |
| Tiberian Dawn description dialog parity vs. original C++ | **3,077 checks, 0 failures** |
| Winhide (Win32) parity vs. original C++ | **7 checks, 0 failures** |
| Winhide (Win32, Tiberian Dawn) parity vs. original C++ | **7 checks, 0 failures** |
| Loadfont (Win32) parity vs. original C++ | **16 checks, 0 failures** |
| Loadfont (Win32, Tiberian Dawn) parity vs. original C++ | **16 checks, 0 failures** |
| Cell parity vs. original C++ | **192 checks, 0 failures** |

All three harnesses now run their data through the **original installed game
assets** as well as synthetic vectors: `SETUP.MIX` (the one plain, unencrypted
MIX in the install) plus the `CONQUER.INI` / `REDALERT.INI` on disk. See
`cpp/harness/mixsample.h`.

## Boundary

The translated module is compiled as a Rust `staticlib` and linked into the C++
side. The first slice uses a plain **C ABI** because the interface is
pointer + length:

```rust
#[no_mangle]
pub unsafe extern "C" fn cnc_base64_encode(
    source: *const c_void, slen: i32,
    dest: *mut c_void, dlen: i32,
) -> i32
```

`cxx` (or `crubit`) is the next step for interfaces with strings, slices,
`Result`, or user types. A C ABI is the right tool for byte-buffer codecs, and
it keeps the generated crate dependency-free.

For a **stateful class** such as CRC the boundary is an opaque handle plus
create/destroy/update/read functions; C++ never needs the Rust struct layout:

```rust
#[no_mangle] pub extern "C" fn cnc_crc_create(seed: i32) -> *mut CncCrc;
#[no_mangle] pub unsafe extern "C" fn cnc_crc_buffer(
    handle: *mut CncCrc, data: *const c_void, len: i32) -> i32;
```

## Pipeline

1. **Extract** the module and its headers into `cpp/extracted/<module>/`.
   The module must not include `function.h`; that header drags in the entire OO
   world. `BASE64.CPP`, `LCW.CPP`, `CRC.CPP`, and `RANDOM.CPP` are good because
   they only include their own header.
2. **Pre-transform unsupported constructs** in the extraction (see below).
3. **Translate** with cpp2rust, native x86_64, `--model=unsafe`:

   ```bash
   cd cpp/extracted
   cpp2rust --model=unsafe --dir=. -o /tmp/base64.rs
   ```

   (`--dir` points at a directory holding `compile_commands.json`; cpp2rust
   resolves the `file` entry relative to its current directory, so run it from
   the extraction directory.)
4. **Normalise** the generated file so it no longer needs `libcc2rs`:

   ```bash
   python3 tools/normalize_cpp2rust.py /tmp/base64.rs rust/cnc_base64/src/generated.rs
   ```

   This strips the cpp2rust prelude, maps `libc::{c_void,c_char}` to `std::ffi`,
   and drops runtime-only derives. `x++` / `x--` become calls to the small
   `postfix` traits in `cnc_base64/src/lib.rs`.
5. **Wrap and test**: hand-write a safe API, add a C ABI wrapper, and run the
   differential harness.

## Case study: Base64

`REDALERT/BASE64.CPP` is 433 lines / 18.9 KB. The translation is 8.1 KB raw and
7.6 KB after normalisation, with no external crates.

### The bitfield trap (critical)

The original uses a bitfield union:

```cpp
struct {
    unsigned O4:6; unsigned O3:6; unsigned O2:6; unsigned O1:6; unsigned pad:8;
} SubCode;
```

cpp2rust does **not** reject this. It emits full-width fields in reverse order:

```rust
pub struct anon_5 { pub O4: u32, pub O3: u32, pub O2: u32, pub O1: u32, pub pad: u32 }
```

The union then grows from 4 bytes to 20, `packet.SubCode.O1` reads uninitialised
memory, and the index into the encoder table goes out of bounds — the first test
run **segfaulted**. This is worse than a compile error: the translation is
memory-unsafe and looks plausible.

The pre-pass replaced the bitfield struct with explicit slices of `Raw`:

```cpp
packet.Raw |= ((unsigned)code & 0x3F) << 18;   // was packet.SubCode.O1 = code;
*dptr++ = _encoder[(packet.Raw >> 18) & 0x3F]; // was _encoder[packet.SubCode.O1]
```

After that the translation is correct. **Any module with bitfields needs this
treatment before translation**; there are 926 bitfield declarations in the
Tiberian Dawn tree.

### Differential result

`cpp/harness/run.sh` links the original `BASE64.CPP` and the Rust `staticlib`
into one binary and compares them on:

- RFC 4648 vectors (`f`, `fo`, `foo`, `foob`, `fooba`, `foobar`, `Hello, world!`)
- every length 1..=64 with a deterministic byte pattern
- the full 0..=255 byte range
- mangled input with newlines and spaces (decoder must skip them)

```
434 checks, 0 failures
```

Rust unit tests (`cd rust && cargo test`) also cover the RFC vectors, empty
input, and round-trips.

## Real assets from the installed game

Synthetic vectors exercise the branches, but they cannot prove the translation
is right on the data the game actually feeds it. All harnesses therefore also
run real asset bytes:

- `cpp/harness/mixsample.h` reads embedded files out of the MIX archives in the
  Steam install (`CNC_STEAM_DATA` overrides the default path, in case the game
  is installed elsewhere). It parses the classic 6-byte header plus 12-byte
  index entries, and skips archives whose index is encrypted — the embedded data
  never is, but without the index it cannot be located. `SETUP.MIX` in the Red
  Alert install is plain, so that is what gets sampled (71 files, 1.78 MB).
- The `.INI` files on disk (`CONQUER.INI`, `REDALERT.INI`) add real text.
- Blob bytes are capped at 64 KiB per file to keep the byte-at-a-time stream
  comparison in the CRC harness linear.

No asset bytes are copied into this repository; the harnesses read the install
at run time. If the install is missing the asset section is skipped and only
the synthetic coverage runs, so the tests still pass on a machine without the
game.

## Case study: LCW decompression

`REDALERT/LCW.CPP` (159 lines) is the third slice and the one the asset pipeline
actually depends on: `LCWPipe` uses it for compressed data pipes and
`2KEYFRAM` uses it for theatre shape key frames. The *compressor* is assembly
(`LCWCOMP.ASM`), so only the decoder is a Rust candidate.

### Pre-pass: pointer truncated to 32 bits

```cpp
copy_ptr = dest_ptr + 4 - ((unsigned) dest_ptr & 0x3);   // clang error on x86_64
```

Casting a pointer to `unsigned int` is an error on x86_64 and a latent bug if
the value were used for more than `& 0x3`. `tools/prepare_lcw.py` switches the
cast to `uintptr_t`, which keeps the `& 0x3` semantics identical (truncation to
32 bits preserves the low two bits) and compiles.

### Pre-pass for the *tests*: no portable compressor

Because the encoder is assembly, `cpp/harness/lcw_diff.cpp` contains a small
hash-chain LZ encoder that emits only command sequences the decoder accepts.
That is a test helper, not part of the migration. Lossless compression makes the
property useful: a byte's decompressed position equals its source position, so
the decoder's "copy from destination" offsets are predictable. Two constraints
had to be honoured or the decoder runs off the end of the buffer:

- the long-run opcode underflows `count` when written with fewer than 4 bytes,
  so the encoder only emits runs of 16 or more;
- every back-reference must point inside the buffer.

It also surfaced a genuine gotcha in the *original* format: the medium and long
"copy from destination" opcodes use an offset from the **start of the
destination buffer**, while the short copy uses an offset back from the
**current position**. The first version of the harness got this wrong; the
reference implementation disagreed with the hand-written expectation, which is
exactly the kind of bug a differential harness is for. Rust unit tests now pin
both offset origins so a future change cannot silently swap them.

### Translation fixes

`tools/patch_lcw_output.py`:

| Fix | Why |
|---|---|
| `write_unaligned` for the long-run word stores | the original writes two 32-bit words at a time through an `unsigned *`, so the destination is not necessarily aligned |
| `wrapping_offset` for `dest_ptr - offset` and `dest_ptr + 4 - (dest_ptr & 3)` | these compute addresses *before* the allocation; `offset()` on such a pointer is UB even when never dereferenced (the loops only compare against it) |

The rest of the arithmetic already uses `wrapping_add` and truncating casts, so
it matches the original's 32-bit unsigned wraparound.

### Differential result

324 checks, 0 failures, covering every opcode at least once, all four
destination alignments, an odd run length, forward-overlapping copies, and
1.78 MB of real asset data compressed by the test encoder and decompressed by
both implementations.

## Case study: RandomClass

`REDALERT/RANDOM.CPP` (181 lines) is the smallest slice: a 15-bit LCG behind
`operator()`, `operator()(int, int)`, and an implicit `operator int`. Nothing
needed rewriting except the seed's width:

```cpp
unsigned long Seed;    // 32-bit on Win32, 64-bit on x86_64 Linux
```

`tools/prepare_random.py` pins it to `uint32_t`. That is not cosmetic: the LCG
`Seed = Seed * 0x41C64E6D + 0x3039` steps by a different amount on each width,
so an unpinned translation produces a different sequence — and the sequence is
what saved games and network replays persist. The same trap appears in the range
helper's `~0L` mask, which becomes `~0`.

The differential harness compares the drawn values *and* the seed field itself
across five seeds, 64–256 draws each, 32 ranged draws, and every low-byte seed
value, so a width regression cannot pass.

## Case study: Fixed-point

`REDALERT/FIXED.CPP` (246 lines) is the first slice with a **union**, 64-bit
intermediate arithmetic, and an ASCII parser. Three separate issues:

1. `unsigned __int64` — the MSVC spelling — becomes `uint64_t`, so the widening
   multiply in `operator*=` is explicit rather than host-dependent
   (`tools/prepare_fixed.py`).
2. `operator<<=` / `operator>>=` shift by a runtime count, which is an x86
   `shl`/`shr` (count masked to five bits) in the original and a debug-mode
   panic in Rust (`tools/patch_fixed_output.py`).
3. The generated class loses the `libcc2rs` runtime traits that carried
   `operator<`, `operator==`, copy construction, and the default constructor.
   The normaliser now rewrites those call sites structurally (paren matching, so
   multi-line nested arguments work), and the crate re-adds `Clone`, `Copy`,
   `PartialEq`, `PartialOrd` and `Ord` for the generated type in terms of the
   same `Data.Raw` field the original compared.

The normaliser also maps the C library calls the ASCII parser makes
(`isspace`, `isdigit`, `atoi`, `strlen`, `strchr`, `strncpy`, `sprintf`) onto a
new `cnc_support::libcshim` module, so the crate still has no external crates.
This is what unblocks the INI parser when it gets migrated.

The differential harness sweeps all 144 value pairs for `*`, `/` and the
conversion to integer, plus ten ASCII inputs.

## Case study: Rect

`REDALERT/RECT.CPP` (198 lines) needed no pre-pass at all, and is the slice that
proved the point about reading the original's semantics rather than assuming
them. `Rect::Intersect` returns the clipped rectangle *and adjusts two optional
out-parameters in place*:

```cpp
if (x != NULL) { *x -= (r.X - X); }
if (y != NULL) { *y -= (r.Y - Y); }
```

They are **decremented**, not set to the intersection's origin, and they are
touched even when nothing was clipped. Two successive versions of my wrapper and
my unit test both got this wrong; the C++ reference (and then the differential
harness) corrected both. The Rust API takes `Option<&mut i32>` and passes the raw
pointer through, because forming `&mut *null` would be UB even when the callee
checks for null — the first version of the C ABI segfaulted for exactly that
reason.

The differential harness sweeps all 100 ordered pairs of ten rectangles, with and
without the out-parameters.

## Case study: RGB / HSV

`REDALERT/RGB.CPP` is the colour maths: `RGBClass`, `HSVClass`, and the
conversion between them. Two things it needed, both of which apply to the
remaining modules.

**A definition living in an untranslatable file.** `PaletteClass::operator==`
is *declared* in `palettec.h` and *defined* in `palettec.cpp`, so cpp2rust never
saw it and emitted a call to a missing `operator_eq`. `palettec.cpp` cannot be
added to the closure: it includes `function.h` and pulls in DirectDraw. The
definition is three lines and needs neither, so it is inlined into the
extraction's `palettec.h` and the reason is recorded there.

**A function that only writes a global.** `RGBClass::Set` writes
`PaletteClass::CurrentPalette`, a global that `palette.cpp` owns. cpp2rust
emitted a reference to a symbol never declared, which is a link error rather
than a compile error. `tools/patch_rgb_output.py` drops the function, and
`tools/prepare_rgb_reference.sh` drops it from the C++ reference too so both
sides are compared without it.

The colour model also carries a trap that only the differential harness catches:
the constructor stores 6 bits per channel (`>> 2`) and the accessor widens with
`(c << 2) | (c >> 6)`. Since `c >> 6` is zero for every 6-bit value, that second
term is dead and 255 reads back as **252**, not 255. Two successive versions of
my unit test asserted 255; the reference corrected both. Every expected value in
`tests/parity.rs` now comes from running the original C++.

## Case study: HSV

`REDALERT/HSV.CPP` is the inverse of the RGB slice, and it needed one thing the
RGB slice did not: **a definition from a second translation unit.**
`operator RGBClass()` is *declared* in `hsv.h` and *defined* in `rgb.cpp`, so
cpp2rust emitted a call with no definition in the closure. The fix is the
multi-TU invocation: list both `hsv.cpp` and `rgb.cpp` in
`compile_commands.json` and cpp2rust translates them into one output, which I had
already proven works. `rgb.cpp` is stored in that closure with the same
`RGBClass::Set` removal the RGB slice applies.

That still left `HSVClass::Set`, whose entire body is "convert to RGB, write it
into the palette global" — so dropping it (as `tools/patch_hsv_output.py` does)
also removes the one call site whose name cpp2rust had numbered inconsistently
(`to_RGBClass_3` at the definition, `to_RGBClass` at the call).

The conversion sweeps every hue/saturation/value triple on a grid in the
harness — 165,720 of them — which is the cheapest way to cover the whole colour
cube coarsely and its boundaries densely.

## Case study: MP (multiple-precision integers)

`REDALERT/MP.CPP` is the big-number library the public-key pipe uses, and the
largest slice so far: 2,348 lines of generated Rust. It is also the module that
validated putting the fixes in the *normaliser* rather than in a per-module
patch, because every one of them recurs:

* **`straw.cpp` as a second translation unit.** `Straw::Get_From` is defined
  there and only declared in `straw.h`, so the closure needs both files.
* **`*--ptr` in three broken shapes.** cpp2rust lowers prefix decrement as
  `*(*p.prefix_dec())`, `*p.prefix_dec()` and `*(*p).prefix_dec()` depending on
  the surrounding expression, and a scalar needs no dereference while a pointer
  does. `cnc_support::postfix::PrefixDeref` resolves the ambiguity by type
  rather than by syntax, and an assignment target keeps the dereference so it
  stays a place. This is the single most reusable fix in the toolchain.
* **`libc::bsearch`** with a C comparator function pointer over the 3,511-entry
  prime table: shimmed in `cnc_support::libcshim`, which needed no external
  crate.

The tests caught a genuine quirk worth recording: the original's
`XMP_Count_Bits` steps the digit count in **32-bit units**, so 2^64 reports as
33 significant bits rather than 65 on a 64-bit-digit build. My first expectation
was the mathematically correct 65; the reference corrected it. `tests/parity.rs`
asserts the original's value and says why, because that is what a translation
must reproduce.

### Completing the surface: 55 entry points, and what they exposed

The first migration exposed ~6 `XMP_*` functions through the C ABI. The
"complete, not minimal" pass exposes **all 55**: `tools/gen_mp_abi.py` writes
`src/abi.rs` straight from the generated signatures (symbol = generated name
lowercased, number suffix kept, so `XMP_Add_30` → `cnc_mp_xmp_add_30`), and
`tools/regen_mp.sh` re-runs it with a count assertion, so a re-translation
cannot silently lose the surface.

Driving the remaining 49 entry points against the compiled reference found one
real translation bug and two properties of the original worth writing down:

* **`++(*p)` mistranslated as `*(++p)`.** cpp2rust maps both prefix orders onto
  the same helper: `XMP_Inc`'s `if (++(*number)) break;` became
  `if (number.prefix_inc_deref())`, which advances the *pointer* and tests the
  wrong cell — so every carry in `XMP_Inc`, and therefore every division
  (`XMP_Unsigned_Div` increments the remainder bit by bit through `Inc`), was
  lost. The normaliser cannot disambiguate this from the generated shape alone
  (both C++ forms lower to the same call), so the fix is a source pre-pass in
  the extraction: `*number += 1; if (*number) break;`. One line of C++; every
  multi-digit division in the module depends on it.
* **`XMP_Is_Small_Prime` is broken in the original.** It passes `&candidate`
  (a `digit *`) to `bsearch` while the comparator dereferences the key as
  `unsigned short *` — it compares bits of the *pointer* against the prime
  table. The fast path never fires; every small "prime" then dies in the
  small-divisors test, so `XMP_Is_Prime(3)` is false on a modern host. The
  translation reproduces this faithfully; the harness excludes the function
  because its outcome depends on stack addresses that differ per process.
* **The modular family has an out-of-bounds read in the original.**
  `XMP_Prepare_Modulus` indexes `_scratch_modulus[sub_precision - 2]`, one
  digit *before* the array when the modulus has significance 1 (value < 2^64).
  Defined garbage in C++, a bounds-checked panic in Rust. The harness restricts
  itself to moduli of significance ≥ 2 and records the restriction.

In the testable domain the parity is exact — bug for bug. With 64-bit digits,
the modular family's 16-bit sub-unit walking sees only the low 32 bits of each
digit, so `(2^64-1)^2 mod (2^64+3)` is `0x...00030007_...FFFD` on *both* sides,
not the schoolbook 16. A translation that "fixed" that would be wrong: it would
stop matching the reference the game was built from. The unit tests pin the
reference values and say why.

## Case study: the data tables

`REDALERT/DTABLE.CPP` and `ITABLE.CPP` are 1,443 lines each of nothing but a
lookup array — no includes, no classes, no code. They are the simplest shape in
the tree, and worth doing anyway for two reasons: they prove the pipeline has no
hidden dependency on there being any code at all, and they are the second
instance of the Win32 width trap (`long DiffTable[]` would double in stride on
x86_64). `tools/prepare_data_tables.py` covers both files.

They also produced the only genuinely new runtime problem in the whole set. cpp2rust
emits the table as `static mut LazyCell<[T; 1424]>`, and `LazyCell` is `!Sync`:
forcing the same static from two threads at once races and poisons the cell, so
`cargo test` (which runs tests in parallel) fails with `LazyCell instance has
previously been poisoned`. The fix is in the crate's accessor rather than the
generated code — a `OnceLock<[T; N]>` whose initialiser is the only thing that
ever forces it, so exactly one thread does. Any module that translates a large
`static` table needs the same wrapper.

The out-of-range behaviour is a *documented divergence*, not a parity failure:
the C++ side has no bounds check and reads whatever follows the table, so the
C ABI returns 0 and says so. That is the one place where "faithful to the
original" and "not undefined behaviour" genuinely conflict, and the harness
records which way it was resolved.

## Case study: Straw and Pipe

`REDALERT/STRAW.CPP` and `PIPE.CPP` are the composition backbone of the asset
pipeline: every decoder derives from `Straw` and every encoder from `Pipe`, and
chains are wired with `Get_From` / `Put_To`. They are migrated on their own
because — unlike the filter classes that derive from them — their own
translation units are *abstract bases with two pointers and two virtuals*, which
is a shape cpp2rust handles without dropping anything.

Getting there produced the two most reusable normaliser fixes in the toolchain:

**1. The base/derived relationship is recoverable.** cpp2rust emits a derived
class in two pieces: `impl Derived { ...own members... }` and
`unsafe impl Base for Derived { ...overrides... }`. The second is not valid Rust
when `Base` is a struct. Rewriting it to `impl Derived` keeps the overrides —
which are the payload the derived type needs — and discards the invalid syntax.

**2. A base's fields can be hoisted.** cpp2rust drops a base class's data from a
derived struct, and the derived methods that use them keep compiling *by
accident*. Hoisting the base's fields into the derived struct fixes that at the
Rust level. Only an actual base contributes (the base/derived pairs are
collected before the rewrite), so a peer class that happens to share a field
name never pollutes the struct.

What still fails, and why: the filter classes (*Base64Straw*, *LCWStraw*, ...)
hit a third problem — after the rewrite the derived type has the same method
twice, once from its own impl and once from the override. C++ override semantics
say the derived declaration wins. Deduplicating by name inside an impl block
requires brace-balanced parsing that survives string literals, which was more
than a turn's worth; that step is the gate for the remaining ~17 pipe modules.

## Case study: LCWStraw, and the assembled compressor

`REDALERT/LCWSTRAW.CPP` was expected to be the easy sibling of `BlowStraw`. It
was the hardest slice so far, because its compress direction calls `LCW_Comp`,
which lives in `win32lib/LCWCOMP.ASM`.

cpp2rust emits the call and leaves the symbol undefined, so the module does not
link. The honest options were to migrate only the decode direction -- which is
what `cnc_lcw` did, and which the objective's "complete, not minimal" clause
rules out -- or to port the assembler. `lcwcomp.asm` is 286 lines and available,
so it was ported to `rust/cnc_lcwstraw/src/lcw_comp.rs`.

Three register-level details had to be transcribed exactly, and each one failed
loudly only through the round trip:

1. **The short-run word stores its bytes in the order the count byte first.**
   `xchg ah, al` before `stosw` means al holds the count nibble plus the
   offset's high bits, so byte 0 is `((count-3) << 4) | (offset >> 8)` and byte 1
   is `offset & 0xFF`. Emitting them the other way round decodes as garbage
   rather than failing to compile.
2. **The `0xFE` run code is four bytes, not three**: `0xFE`, a 16-bit count,
   then the byte being repeated. `mov al, ch` at the end is what stores that
   fourth byte -- ch holds the byte because `xchg ecx, eax` swapped the count
   into eax and left `(cur << 8) | 0xFE` in ecx.
3. **The run-length block's `dec edi` is unconditional**, so a run that reaches
   the end of the data loses one byte from both its length and its advance, and
   that byte comes back out as a literal on the next iteration. Getting this
   wrong makes a run that ends exactly at the end of the input emit one byte too
   many -- the decoder returned 801 for an 800-byte payload, and the first 800
   bytes were all correct, which is the worst kind of bug to have.

A fourth detail is a correctness constraint inherited from the original rather
than a translation artefact: the decompressor places the compressed block at
`Buffer + BlockSize + SafetyMargin - CompCount`, and `SafetyMargin` is
`BlockSize / 128 + 1`. A block whose compressed form is not smaller than
`BlockSize + SafetyMargin` therefore makes that pointer run off the front of
the buffer. With `BlockSize = 64` there is one byte of slack and real data does
not fit, so 64 is excluded from the harness and the reason is documented there.

Verification is the part worth being precise about. **nasm is not available in
this environment**, so the assembled original could not be linked for a direct
byte-for-byte comparison. Instead the harness checks the port three ways: the
compressed bytes round-trip through the Rust decompressor; through the real
`LCW_Uncomp` from `lcw.cpp`; and through the original C++ `LCWStraw`'s own
decompress direction. The C++ side's *compressor* is the port, via a documented
trampoline, because `LCWStraw.cpp` references `LCW_Comp` unconditionally and
cannot be linked without it -- so comparing the two compress outputs would be
circular, and the harness does not claim to.

## Case study: BlowPipe, and the missing sink

`REDALERT/BLOWPIPE.CPP` is the write-side sibling of `BlowStraw`, and it
completes the Blowfish pair. Same closure shape (`blowpipe.cpp`, `blowfish.cpp`,
`pipe.cpp`), same two pipe patches, same normalizer fix from the BlowStraw
round (no `'for_body: loop` in the output, asserted in the regen script).

One thing it needed that BlowStraw did not: a **sink**. `Straw::Get` returns 0
when `ChainTo` is null, so a lone straw at least fails loudly; `Pipe::Put`
returns `length` when `ChainTo` is null, so a lone pipe reports success while
its transformed output **silently vanishes**. Every write-side family member
needs something that collects bytes, and the closure ships none, so the crate
exports a `SinkPipe` with the same shape as the source straw on the read side:
a `Kind::Sink` dispatch arm, a `#[repr(C)]` struct so the base prefix cast is
valid, and an `Rc<SinkState>` so the segment's second reference cannot outlive
the struct's.

The interesting reference values are the ones that look wrong until you read
the C++:

* `Put` of 10 bytes returns **8**, not 10 -- it counts bytes *emitted*, and the
  trailing 2 are staged.
* `Flush` then returns **2**, and those 2 bytes come out **un**transformed.
  `Flush` only emits the staging buffer; it does not finish the block.
* `Put` of 5 bytes returns **0** and `Flush` returns 5, all verbatim -- the
  engine never ran, because fewer than 8 bytes is not a whole block.

The harness compares keyed requests in both directions across 29 sizes (put,
flush, sink count and ciphertext), unkeyed pass-through across 19, and 93
chained checks with a second keyed pipe behind the head.

## Case study: BlowStraw, and a normalizer bug it found

`REDALERT/BLWSTRAW.CPP` was expected to be the easy sibling of `Base64Straw`.
It was not, and the reason generalises.

The first test run segfaulted inside `BlowfishEngine::Submit_Key`. The backtrace
pointed at `(*p_ptr.postfix_inc()) ^= data;` in the key-scheduling loop, where
`p_ptr` walks `P_Encrypt[0..18]`. Walking past 18 entries means the loop never
ended, and it had not:

```rust
'loop_: while ((index) < ((ROUNDS as i32) + (2))) {
    'for_body: loop {          // <- no break, no condition
        ...
        (*p_ptr.postfix_inc()) ^= data;
    }
    index.postfix_inc();
}
```

The `'for_body` label was **promoted from a plain block to a `loop`**, which
deleted its exit condition. The culprit was `strip_goto_block`, which promoted
*every* `'name: {` to `'name: loop {` so that `goto!('label)` could `continue`
into it. cpp2rust also emits plain labelled blocks for ordinary loop bodies,
and those are not jump targets.

The fix restricts the promotion to labels that `crate::goto!('label)` actually
references:

```python
jumped = set(re.findall(r"crate::goto!\('([a-z_][a-z0-9_]*)\)", text))
for label in jumped:
    text = re.sub(r"(?<![\w])'" + label + r": \{", "'" + label + ": loop {", text)
```

This is a **correctness fix in the normalizer, not a per-module patch**, and it
was verified against the already-green `cnc_blowfish`: re-normalising
`blowfish.cpp` now reproduces that crate's checked-in output exactly, which it
did not before. Any module whose C++ contains a `for` body lowered to a
labelled block was silently emitting an infinite loop before this.

The second problem was that **no straw in this closure supplies data**.
`Straw::Get` returns 0 when `ChainTo` is null, so a lone `BlowStraw` -- keyed or
not -- produces nothing, and the crypto is unobservable. The crate therefore
exports a `SourceStraw` (an ordinary API addition, not migrated code), and the
harness defines the matching C++ fixture. Two details made it work:

* `#[repr(C)]` on `SourceStraw` is load-bearing. The segment is handed to the
  chain through a prefix cast (`*mut SourceStraw as *mut Straw`), so `raw` must
  be the first field at a known offset; rustc is otherwise free to reorder.
* `SourceStraw` holds an `Rc<SourceState>` so the segment's second reference
  cannot outlive the struct's.

The harness compares keyed requests in both directions across 29 sizes, unkeyed
pass-through across 19, and 93 chained checks where a second keyed straw stands
behind the head -- the last is the one that would catch a regression to the
static base call.

## Case study: Base64Pipe and the chain dispatch gap

`REDALERT/B64PIPE.CPP` is the write-side sibling of `Base64Straw` and the first
pipe-family member where **correctness, not just compilation, was at stake**.

`tools/patch_pipe_inherited.py` had already qualified the *outbound* calls
(`self.Put(...)` -> `Pipe::Put(chain, ...)`) so a segment's own `Put` forwards
to the base instead of recursing. But the base's forwarding is the hard half:

```rust
unsafe fn Put(&mut self, mut source: *const c_void, length: i32) -> i32 {
    if !((self.ChainTo).is_null()) {
        return (unsafe { (*self.ChainTo).Put(source, length) });   // static!
    }
    return (length);
}
```

`(*self.ChainTo).Put(...)` is a *static* call into `Pipe::Put`. In C++ it is a
virtual call, so the segment standing downstream runs its own override -- which
is the entire point of the pipe family. With a static call, a `Base64Pipe`
linked behind another pipe silently runs the base implementation: nothing is
converted, nothing is staged, and the only symptom is a test that expects data
to have arrived and finds it has not. Every pipe-family module had this hole.

`tools/patch_pipe_dispatch.py` closes it by generating, from the derived types
found in the closure:

1. a `Kind: PipeKind` field appended to the base struct **at the end of the
   hoisted prefix** -- it must sit before any derived fields, or the base
   prefix cast used by the dispatcher reads past the end of the base;
2. a rewrite of each forwarding call in the base to `pipe_dispatch_Put(...)`;
3. a dispatcher that matches `(*p).Kind` and invokes the matching derived
   implementation, falling back to the base for the base itself;
4. a `Kind` write in each derived `construct`, with an `impl Default` so a
   zero-initialised segment is the base variant, matching C's vptr of null.

Two C-linkage traps in the harness cost real time and are worth naming. A
block-scope `extern void f(void*, void*)` re-declares the function with C++
linkage and silently shadows the top-level `extern "C"` one, which surfaces as
`undefined reference to f(void*, void*)`; and a null `next` passed to a C ABI
that dereferences it segfaults, which the C++ side of the build would never do
because `Put_To(nullptr)` is legal C++ there.

The harness compares real source bytes, all 201 synthetic lengths in both
directions, eight chunked writes, and -- the important one -- **452 chained
checks**, each of which puts a second segment behind the head and verifies the
tail received the data.

## Case study: Base64Straw

`REDALERT/B64STRAW.CPP` is the fourth pipe-family member and the first with a
*non-trivial* closure: `b64straw.cpp` + `base64.cpp` (the codec it drives) +
`straw.cpp` (its base). Unlike CRCStraw it takes a constructor argument
(`ENCODE` / `DECODE`), so cpp2rust emits a `construct` method that must be
driven from the wrapper's `new`.

One coding-control detail worth recording: the direction is stored as a C
`typedef enum`, which cpp2rust lowers to `u32` plus `_ENCODE` / `_DECODE`
constants. The wrapper converts its Rust enum to that integer explicitly rather
than relying on the enum representation, so the two stay in agreement.

A C-linkage trap in the harness is also worth naming: a block-scope
`extern void f(void*, void*)` re-declares the function with **C++ linkage** and
silently shadows the top-level `extern "C"` declaration, which shows up as
`undefined reference to f(void*, void*)` at link time. Declarations for the C
ABI belong in exactly one `extern "C"` block at file scope.

## Case study: CRCPipe

`REDALERT/CRCPIPE.CPP` is the write-side sibling of `CRCStraw` and completes the
CRAC pair. Same three-TU closure (`crcpipe.cpp`, `crc.cpp`, `pipe.cpp`).

Two lessons from it:

1. **The CRC engine fix applies to every closure that includes it.**
   `crcpipe.cpp` owns a `CRCEngine`, so the bulk loop's 32-bit read from an
   unaligned buffer is present here too — and the harness caught it as
   "misaligned pointer dereference" on the very first test run. Re-running
   `tools/patch_crc_output.py` over the pipe's translation fixed it. The rule
   generalises: *any* closure carrying a codec TU needs that codec's patch.
2. **A re-translation must re-apply every manual step.** Regenerating the
   translation dropped both the engine patch *and* the `Pipe::Put` recursion
   fix, silently. `tools/regen_crcpipe.sh` now applies both and asserts them, so
   a bare re-translation cannot look green by luck.

The harness compares real asset bytes, all 201 synthetic lengths (which cross
the staging boundary in every phase), and eight chunked-write splits — the last
one because accumulation must be identical whether data arrives in one `Put` or
many.

## Case study: CRCStraw

`REDALERT/CRCSTRAW.CPP` is the first of the pipe family migrated as a crate, and
the first `class X : public Straw` that translates. Its closure is **three**
translation units: `crcstraw.cpp` (the filter), `crc.cpp` (the `CRCEngine` it
owns), and `straw.cpp` (the base class it derives from) — cpp2rust only emits
what it can see, and `Straw::Get_From` and `CRCEngine::operator()` are defined in
their own files.

Three things this slice needed that the standalone modules did not:

1. **The base's fields are hoisted.** `CRCStraw : Straw` gains `ChainTo` /
   `ChainFrom` from `merge_same_type_impls` + `hoist_base_fields`, so the derived
   struct is complete.
2. **An inherited call must be qualified.** The body calls `Straw::Get`, which
   after flattening resolves to `self.Get` — the derived override. Left as-is
   the module recurses into itself until the stack overflows (the failing test
   showed exactly that). The generated code is rewritten to
   `Straw::Get(chain, ...)` with `chain` reinterpreted as the base prefix.
3. **Base/derived pointer conversion.** `CRCStraw` and `Straw` share a prefix,
   so `&mut CRCStraw` is passed to `&mut Straw` through a pointer cast.

The differential harness pins the observable behaviour: a chain with nothing
downstream delivers no data, so `Get` returns 0 and the accumulator stays at the
engine's initial value. The engine comparison itself lives in `crc_diff.cpp`,
which uses the same translated `CRCEngine`.

## Case study: Blowfish and LCW-uncmp

`REDALERT/BLOWFISH.CPP` (596 lines) is the cipher used for encrypted pipes. Its
tables are `unsigned long`, so `tools/prepare_blowfish.py` pins them to 32 bits:
on x86_64 the 18-entry P array and the four 256-entry S boxes silently double in
size and every round key is wrong. The harness cross-decrypts — Rust
ciphertext through the C++ engine and vice versa — which only passes if the
tables match bit for bit.

`REDALERT/LCWUNCMP.CPP` is the *other* LCW decoder (the IFF reader's), and it
needed exactly the two pre-passes `LCW.CPP` did: the width pin and the
pointer-to-32-bits cast. `tools/prepare_lcwuncmp.py` covers both, which is why
re-copying the original file and re-preparing is a one-command operation.

Its harness reuses the LZ encoder from the LCW harness verbatim rather than
keeping a second copy — the first attempt at a duplicate drifted and produced a
heap overflow in the *encoder*, which is a good reminder that the test helper
needs the same review as the code under test.

## Case study: SHA-1

`REDALERT/SHA.CPP` (315 lines) is the third inheritance-free algorithm and the
cleanest slice in the set: no `virtual`, no base class, no bitfields. Two things
were needed.

**The digest union pins the whole module to 32 bits.** `sha.h` stores the digest
as `union { unsigned long Long[5]; unsigned char Char[20]; }`. Five 32-bit words
are exactly the 20 bytes `Char` assumes; on x86_64 Linux the same union is 40
bytes wide and the two aliases stop sharing storage, so the digest would be
silently wrong. `tools/prepare_sha.py` pins `long` to `int32_t` throughout. This
is the same trap as `RandomClass`'s seed, one layer deeper.

**`Init()` is placement-new, and cpp2rust does not translate it.** `Init` does
`new ((void*)this) SHAEngine`, which re-runs the constructor: zero the counters
and load the five SHA-1 constants into `Acc`. cpp2rust emits a `Box` that is
leaked and discarded, so the engine is never reset — and because `Box::leak` is
not observable, the failure is invisible in debug builds. `tools/patch_sha_output.py`
rewrites `Init` as the field-wise construction the placement new performs.

`tools/patch_sha_output.py` also has to deal with the fallout of the width pin:
`_rotl` was two template instantiations (`long` and `int`, numbered `_rotl_1`
and `_rotl_2`) that become one after the pin, so the second name has no
definition; and three places carry the reversal through 64-bit `long`
arithmetic where the original used 32-bit `long`.

The result is checked against RFC 3174 vectors *and* against the original C++,
so a failure identifies which side is wrong rather than just "they differ".
`million_a` is the case that catches a width error: the 64-byte partial-block
path only appears there.

`Sha1` wraps its engine in `UnsafeCell`. The C++ `Result() const` caches its
digest in a mutable member, and writing through a pointer derived from `&self`
is undefined behaviour — it verifies in debug and **miscompiles in release**,
which is a good argument for modelling the cache properly rather than casting.

## Case study: CRC

`REDALERT/CRC.CPP` (133 lines) is a plain class, `CRCEngine`, with no
inheritance. It is the first translated **stateful** module, so it exercises the
class path and the width assumptions that the Base64 codec did not.

### 32-bit `long` must be pinned before translation

The original is Win32 code: `long` is 32 bits, the staging buffer is a 4-byte
union, and `_lrotl` is an MSVC intrinsic. On x86_64 Linux `long` is 64 bits, so
translating verbatim would make `StagingBuffer` 8 bytes and read past the buffer.
`tools/prepare_crc.py` rewrites the extraction first:

```cpp
typedef int32_t cnc_long;
static inline cnc_long cnc_lrotl(cnc_long value, int shift) { ... }
// long CRC; union { long Composite; char Buffer[sizeof(long)]; }
//   -> cnc_long CRC; union { cnc_long Composite; char Buffer[sizeof(cnc_long)]; }
```

This is the same class of pre-pass as the bitfield rewrite: a width or layout
assumption that the translator copies literally.

### Two semantic fixes in the generated code

cpp2rust emits the class correctly (constructor, `operator()` overloads, the
inline `Value`/`Buffer_Needs_Data` helpers), but two C++ assumptions become
undefined behaviour or a panic in Rust:

1. **Unaligned loads.** The bulk loop casts an arbitrary `char const *` to
   `long const *`. The generated `*const i32` dereference is UB when the caller's
   buffer is not 4-byte aligned. `tools/patch_crc_output.py` changes it to
   `read_unaligned()`.
2. **Signed overflow.** `_lrotl(CRC, 1) + value` wraps in 32-bit MSVC. Rust `+`
   panics in debug builds, so the patch uses `wrapping_add`.

The patch script asserts that both patterns were found, so a re-translation with
a different shape fails loudly rather than silently reintroducing the bug.

### Normalising a translated class

The normaliser now also removes the `libcc2rs` class machinery that a struct-only
module never triggered: `CppFromUnsafe` / `#[cpp_from]` / `#[cpp_into]`,
`DefaultConstructibleUnsafe` impls, and `<T>::zero_init()` (mapped to
`std::mem::zeroed()`). The result still has no external crates; `postfix_inc` /
`postfix_dec` come from the shared `cnc_support` crate.

### Differential result

`cpp/harness/crc_diff.cpp` compiles the pre-transformed extraction as the
reference and links the Rust `staticlib`. It compares:

- every length 0..=64 at every 4-byte alignment, for five seeds
- the full 0..=255 byte range and a 4096-byte pseudo-random buffer
- block updates, byte-at-a-time updates (checked after every prefix), and the
  one-shot helper

```
132660 checks, 0 failures
```

The C++ side is compiled with `-fwrapv`, and uses the same `int32_t` extraction,
so it reproduces the original Win32 semantics rather than the host's 64-bit
`long`.

## What translates cleanly

- free functions and plain `struct` / `class` with no inheritance
- method classes (constructors, inline and out-of-line methods, operator
  overloads) as long as there is no inheritance
- fixed-width integers, raw pointers, arrays, `static` tables
- unions **without** bitfield members
- simple templates (instantiated per use by cpp2rust)

What does not: concrete inheritance, virtual methods with bodies, bitfields
(silently wrong, see above), `goto`, exceptions, `dynamic_cast`, `const_cast`.
Even classes that translate need a review for `long` width, unaligned access,
and signed overflow.

## Unblocking the remaining modules

Two blockers stood between the migrated slices and the other 70 candidates.
Both were attacked directly; one is solved, one is only partly.

### 1. The header closure — solved, and measured

A candidate failed not because of its own code but because a header in its
closure included a Win32 CRT header that does not exist on Linux. Probing every
candidate's `<...>` include against the compiler's own search paths gave the
exact list of 14 missing headers, of which only three mattered:
`<io.h>` (via `wwfile.h`, reached by `xstraw.h`), `<new.h>` (via `sha.h`) and
`<windows.h>`.

`cpp/win32shim/` now provides them:

| Shim | Provides |
|---|---|
| `io.h` | `_open/_read/_write/_close/_lseek/_eof/_filelength/_chsize`, the `O_*` and `SH_DENY*` constants, and `_dos_getftime`/`_dos_setftime` |
| `new.h` | the `<new>` allocation API (an alias, since it is portable already) |
| `windows.h` | the dozen scalar typedefs the closure needs (`HANDLE`, `HWND`, `RECT`, the callback conventions) — **no API calls** |
| `types.h`, `mem.h`, `share.h`, `dos.h`, `direct.h`, `i86.h` | small aliases or POSIX-mapped declarations |

`cpp/win32shim/win32shim.cpp` implements the POSIX-backed ones, so the shim is
usable for real (and differentially tested) code rather than only parseable.

`tools/extract_module.py` copies a module *and its project-header closure* —
copying only the `.cpp`/`.h` loses `xstraw.h`, copying the whole game directory
pulls in `function.h`, and neither is right.

Two source-level MSVC-isms also had to be pre-passes rather than flags
(`-fms-compatibility` and `-fpermissive` do not cover either):

- `tools/fix_friend_defaults.py` — Clang rejects a default argument on a `friend`
  declaration.
- `tools/fix_dependent_typename.py` — Clang rejects `T::RemainderTable` without
  `typename` inside a template.

**Measured effect:** modules producing substantive Rust output went from **24 to
39** out of 73 candidates (`tools/trial_batch.py`), and the 14 that still fail
each fail for a stated, individually-diagnosed reason.

The 16 that still fail are diagnosed individually in that tool's output, and each
fails for a stated reason: a real Win32 API call (`GetKeyState`, `CreateFile`) so
the translation would not link, a missing vendor header (`mgenord.h`, `rtq.h`),
or a genuine typo in the shipped source (`lzwotraw.cpp` spells one local
`staging_buffer` and uses it as `stageing_buffer`).

### 2. Inheritance — partly solved

The feasibility note said cpp2rust supports "plain structs and inheritance from
a pure-virtual base". The real rule is narrower than that in one direction and
wider in another:

- **A base with no data members.** The feasibility note predicted this case
  flattens, and `LZWStraw : public Straw` — two chain pointers, no virtuals
  overridden — does. But a base with no data members and *overridden virtuals*
  does **not**, and that is the correction `RAMFileClass` forced: cpp2rust keeps
  the constructor and the destructor and drops every overridden method. See the
  `cnc_ramfile` case study for the measurement.
- **A base with data, virtuals, and out-of-line members is reachable.** The
  feasibility note records concrete inheritance as the hard case, and for a
  module that only *overrides* the base it is: `RawFileClass`'s sixteen methods
  live in `RAWFILE.CPP`, so the translation unit has none of them. But a module
  that also *calls* the base's members needs the base in the closure, and once
  it is there — `bfiostub.h`, non-virtual, inline — cpp2rust emits all of them,
  hoists the base's fields, and keeps the qualified calls' dispatch. See the
  `cnc_bfiofile` case study.
- **A base with data members does not**, and this is the case that matters.
  `LZW.CPP` is the decisive example: `BufferStraw : public Straw` looks
  self-contained, translates cleanly, and then fails with `no method named 'Get'
  found for struct BufferStraw`, because `Straw`'s two chain pointers were
  silently dropped and `Straw::Get` was never flattened onto the derived type.
  See `docs/repro-lzw-inheritance/`.

So the whole `Straw`/`Pipe`/`BufferStraw`/`BufferPipe` layer — the composition
backbone the non-OO modules sit on — is blocked by this one rule, which is a
large part of why the remaining candidates need more than the header shims.

Making it work needs a **flatten-the-base pre-pass**: hoist the base's fields
into the derived class and forward the base's methods to them. That is mechanical
but it is a real transformation with real risk (two-step construction, slicing,
`protected` access), so it is worth doing per class with a differential test
rather than as a batch.

## Case study: the lzo family, and rewriting `goto` as a state machine

`REDALERT/LZO1X_D.CPP` (the decompressor) and `LZO1X_C.CPP` (the compressor)
are the modules the categoriser blocks on `goto`: both jump *forward* into the
middle of nested loops (`goto first_literal_run`, `goto match`,
`goto m3_m4_offset`), which is exactly the shape cpp2rust's block-label
lowering cannot express — a forward jump to a sibling block has no Rust label
equivalent.

The unblock is a source pre-pass with a proof attached. Each function is
restructured as an explicit state machine: one outer `while`/`switch` loop,
every original label becomes a state named for it, every `goto` becomes a
state assignment, and every edge is checked against the original control flow
(the subtle ones are written down in the file: which entries skip which loop
tests, and that `m3_m4_offset:` is the *tail of the extended-match branch*, so
the short-length paths fall into it). The proof is differential: the harness
compiles the **original goto-based source** — renamed with `-D` so both sides
link into one binary — and compares compressed streams byte for byte across
synthetic corpora and real SETUP.MIX asset bytes (152 checks, 0 failures).

Two real bugs surfaced on the way, both in the original:

* `LZO1X_C`'s `goto m3_m4_offset` targets the tail of the *other* branch; the
  first state-machine draft routed the fall-through paths straight to the loop
  tail and silently dropped the two offset bytes per extended match. The
  harness caught it in one run (the streams diverged at byte 9).
* `LZOPipe` allocates its LZO dictionary with `new char [64*1024]` — the
  32-bit size of 16384 pointers. On this 64-bit host the compressor writes
  16384 × 8 bytes and the original crashes in its own `lzo1x_1_compress`.
  The extraction (and the harness's patched reference) use
  `LZO1X_MEM_COMPRESS`, the pointer-size-aware constant `lzo1x.h` already
  defines.

The pipe wrappers (`LZOPipe` here, `LZOStraw` in the straw family) reuse the
pipe-family dispatch machinery. Making that machinery reusable surfaced two
more normaliser-wide fixes:

* cpp2rust's physical layout varies run to run — sometimes `pub struct X { ...
  } impl X {` is one line, sometimes a dozen. `normalize_cpp2rust.py` now
  splits top-level items (and struct fields) onto their own lines up front, so
  the pipe patches and per-module line cuts anchor on shape, not luck.
* `patch_pipe_inherited.py` and `patch_pipe_dispatch.py` were tightened to
  find `impl`/`struct` blocks by brace matching instead of line-anchored
  regexes, and their rewrite patterns made whitespace-tolerant
  (`self . Put ( ... )` is the same call as `self.Put(`).

Two original-code properties worth recording for anyone touching these paths:

* `XMP_Is_Small_Prime`-style pointer misuse has an lzo cousin: nothing here is
  broken in the lzo algorithms themselves — the bugs are the 32-bit dictionary
  size and nothing else.
* `lzo1x_decompress` defines `TEST_IP` as `1`, so it trusts its input exactly
  as the game does; the safe wrapper bounds nothing the original didn't.

## Case study: Palette, and restoring the dropped `Set` methods

`PaletteClass` (`REDALERT/PALETTEC.CPP`) looked unreachable for the same reason
`RGBClass::Set` was dropped from `cnc_rgb`: it references
`PaletteClass::CurrentPalette`, a reference whose storage is the
`CurrentPalette[]` byte array declared in `pal.asm`. But the class itself is
inheritance-free — an `RGBClass[256]` with inline indexing and a handful of
adjusting routines — so the only real problem is that one external symbol, the
same situation as the `LCW_Comp` assembly routine.

The fix is ownership, not stubbing: the `cnc_palette` crate supplies the
storage the ASM array provided, as a process-global, and the generated
`RGBClass::Set` is redirected at it. That un-drops three methods at once:

- `RGBClass::Set` — restored in `cnc_rgb`, its body routed through
  `cnc_palette::set_index` with the two `Raw_*` VGA-register calls left exactly
  where the original has them (they are commented out on Win32, so they are
  no-ops there and stay no-ops here).
- `HSVClass::Set` — restored in `cnc_hsv`: convert to RGB, the same two no-ops,
  the same routed write.
- `PaletteClass::Adjust/Partial_Adjust/Closest_Color/operator==` — all
  generated for the first time, no redirect needed.

Mechanics worth recording:

- cpp2rust lowers `PaletteClass::CurrentPalette` to a `LazyCell` static
  referencing an undeclared `CurrentPalette_4`; the whole generated cluster
  (SyncCell wrapper, init fn, OnceLock, both accessors, and the statement in
  `__cpp2rust_init_globals`) is cut by `tools/patch_palette_output.py`, with
  assertions that nothing survived.
- `RGBClass::Set`'s closing brace is *not* at the four-space indent a lazy
  regex stops at — the patch finds the body by brace matching, the same
  discipline as `strip_assign_unsafe` in the normaliser.
- The negative-index wrap is preserved: the original converts `int color` to
  `unsigned` before the `% COLOR_COUNT`, so `Set(-1)` lands on entry 255. The
  unit test pins it.
- Differential harness `cpp/harness/palette_diff.cpp` compares the real C++
  (`palettec.cpp` + `rgb.cpp`, with the harness defining `::CurrentPalette`)
  against the crate: 38 checks, 0 failures. One trap: the C++
  `RGBClass(int, int, int)` constructor stores channels `>> 2`, so the harness
  must shift gun values back up before constructing the reference side.

## Case study: PKStraw, and a closure with the key machinery inside it

`cnc_pkstraw` is the largest closure so far: nine translation units
(`pkstraw.cpp`, `pk.cpp`, `mp.cpp`, `blowfish.cpp`, `sha.cpp`, `rndstraw.cpp`,
`random.cpp`, `blwstraw.cpp`, `straw.cpp`). `PKStraw` wraps a blowfish session
key with RSA -- the exchange is four PK blocks, because the blowfish key is 56
bytes and `Plain_Key_Length` rounds that up to whole 15-byte blocks -- and the
whole long-precision engine rides along inside the closure. Five things only
showed up here:

- **`digit` is `unsigned long`, and that is 64 bits on this host.** `mp.h`
  defines it that way and the engine's `precision * sizeof(digit)` arithmetic
  assumes 32 (`UNITSIZE` is 32). Unpinned, a 122-bit modulus decoded from its
  DER encoding as a 57-bit one: `XMP_Signed_Decode` walks the buffer backwards
  in *bytes*, and half the value lands outside the region that is read back.
  `tools/prepare_pk_digits.py` pins `digit` to `uint32_t` along with every
  `unsigned long` local in the engine, the blowfish tables (the same pin the
  `blowfish`/`blwstraw` extractions already apply, or this closure's blowfish
  would disagree with `cnc_blowfish`), and the two `long` constants. Note the
  shipped block sizes are `(BitPrecision-1)/8` and `+1`, so a key pair only
  round-trips when the modulus fills whole bytes -- the harness uses a
  128-bit modulus for that reason.
- **Three segments, not one, call the base's `Get`.** `patch_pipe_inherited.py`
  has to run once per derived type: the PK straw, the blowfish straw it embeds,
  and the random straw the encrypting side draws from. Leave any of them out and
  the call recurses into the derived method forever.
- **The base prefix has to be identical in every segment.** The dispatcher reads
  `(*p).Kind` through a `*mut Straw` prefix cast, so `Kind` must sit at the same
  offset everywhere. The normalizer's generated `Straw` puts `Kind` behind its
  `Source` field (offset 24), while the flattened derived types put it at 16 --
  dispatch on an embedded `BlowStraw` then read the low bytes of its engine
  pointer as a discriminant. `patch_pkstraw_output.py::align_base_prefix`
  rewrites all four structs to one canonical prefix.
- **`memmove` is not `copy_nonoverlapping`.** `BlowStraw::Get`'s
  `memmove(&Buffer[sizeof(Buffer)-incount], Buffer, incount)` deliberately
  overlaps: it slides a partial block to the end of the staging buffer. cpp2rust
  lowered it to `copy_nonoverlapping`, which is undefined behaviour the moment
  the ranges overlap -- the debug build aborts and a release build is free to
  miscompile it. That is the whole reason `memmove` exists.
- **`Int::Error` is defined -- in `INT.CPP`, which no closure carried.**
  `int.h` declares `static int Error;` and every inline method assigns to it,
  and `REDALERT/INT.CPP` defines it (along with `Carry`, `Borrow` and
  `Remainder`) for the `bignum` instantiation. The shipped file spells those
  definitions as `int bignum::Error = 0;`, an MSVC-ism clang rejects with
  `template specialization requires 'template<>'` -- which is why the file never
  made it into any closure and the statics were assumed missing. Both harnesses
  carried a hand-written `template<> int Int<64>::Error = 0;` and the patches
  carried a `OnceLock` stand-in. `tools/fix_template_specialization.py` adds the
  prefix clang wants, `INT.CPP` is now part of the `ini`, `pkstraw` and `pkpipe`
  closures, and the definitions come from the shipped source: measured, not
  assumed.

The pipe half of the exchange (`cnc_pkpipe`) is the same closure with `Pipe`
as the base, and it added one more: `Pipe::Put_To` on a base prefix links
`ChainTo` straight to the next segment, while the original's `PKPipe::Put_To`
*also* links its embedded blowfish pipe into the chain. A shim that enters
through the base leaves the payload unencrypted; it has to enter through the
derived override. The same closure also needs a sink segment (a `Pipe` whose
`Kind` is `Sink` and whose `Sink` field points at the buffer to fill), because
this direction has no natural source.

The key exchange is also the one place where the *shipped* design shows through
a differential test: the first `Get` of exactly `Encrypted_Key_Length()` bytes
is consumed entirely by the key exchange, and every later `Get` is payload. Ask
for more than the wrapped key in one call and the segment keeps serving the key
block, which is what the original does too.

## Case study: INIClass, and the closure that reads everything else

`REDALERT/INI.CPP` (1.3k lines, plus `READLINE.CPP`) is the settings database
every other module reads its configuration from. Three things make it the
deepest closure so far: it is the first with **two** dispatch families at once
(`Load` reads through the straw chain, `Save` writes through the pipe chain),
it is the first that carries a **template list with non-template bases**
(`listnode.h`), and it is the first whose sections hold real state — the
`GenericList` sentinels link to each other, so the object cannot move after it
is built.

### Pre-pass: trim the closure to its stream half

`tools/prepare_ini.py` drops the `Load(FileClass &)` / `Save(FileClass &)` /
`Read_Line(FileClass &)` overloads. They are adapters that bind a
`FileStraw(file)` temporary to a non-const reference — an MSVC-ism modern clang
rejects — and they are the only reason the whole `wwfile.h` closure is in the
header. Every call site in the game feeds a straw, so the stream overloads they
delegate to are what matters, and `function.h` is dropped from `readline.cpp`
the same way. The remaining closure is 15 translation units: `ini.cpp`,
`readline.cpp`, the straw/pipe families it drives, `pk.cpp` (for
`Put_PKey`/`Get_PKey`), `fixed.cpp`, `crc.cpp`, and the random/SHA units
`pk.cpp` reaches for while parsing.

### Two dispatch families, two stub ends

`INIClass` is a database, not a filter: it consumes the whole input before it
can answer anything and produces the whole output in one go. So both chains
need an end the crate itself provides — a `Source` straw that serves a fixed
buffer and a `Sink` pipe that stores what is pushed through it. Both are
ordinary API (a segment whose `Kind` tag routes the dispatcher at a buffer),
not migrated code, and `patch_pipe_dispatch.py` gains one arm per family.
`Sink` *appends* where the pipe families' `Source` prepends, because that is
which end each chain writes to.

### `listnode.h`: sentinels that have to be linked in place

`List<T>` and `Node<T>` derive from `GenericList`/`GenericNode`, and
`GenericList`'s constructor links its two sentinels into a closed ring. Two
consequences that only bite here:

* cpp2rust leaves every `List<T>`/`Node<T>` instantiation a flattened copy of
  the base's fields, and its generated `construct` links a **local** — which
  hands out links into a dead stack frame. `patch_ini_output.py` emits
  `construct_list`, which links the members in place, and `Ini::new()` boxes
  the class so the links stay valid for its lifetime.
* The **destructors** are what make `Delete` terminate. cpp2rust drops them
  entirely, and without the node unlink inside `~GenericNode`, `GenericList`
  `Delete`'s walk revisits the node it just freed — the harness aborts with
  `free(): double free detected`. The patch emits both `Drop` impls in the
  original's order: the entry list, the duplicated strings, then the unlink.
  The strings themselves are `strdup`'d, so they are released with the C
  heap's `free`, not the Rust allocator's.

The merged `GenericList::Delete` cpp2rust emits is also wrong in a way that
took a debugger to see: it boxes the **base** pointer, so it frees a 16-byte
allocation with the derived type's layout. The patch gives each instantiation
its own `Delete` that boxes the derived pointer — which is also what runs the
destructors that unlink the nodes.

### `IndexClass`, and a `delete[]` that is really a `Vec`

`IndexClass<T>` (from `search.h`) sorts its table with a comparator function
pointer — `qsort`, which the shim now provides per family — and allocates the
table with `new T[n]`, frees it with `delete[]`. cpp2rust lowers the pair as
`Vec::from_elem` + `mem::forget` / `Box::from_raw(slice::from_raw_parts_mut(p,
malloc_usable_size(p)/n))`. `malloc_usable_size` reports the **rounded-up**
size, so the `Box` carries a larger capacity than was allocated and dropping
it hands the allocator the wrong layout. The count the original allocated
with is the index's own `IndexSize` at both `Clear` and
`Increase_Table_Size`, and the buffer's own `Size` in `Buffer::Reset`, so the
frees are spelled as the `Vec` they are. (The same shape appears in the
`CacheStraw` closure and is fixed there the same way; the LZ and SHA families
keep the raw spelling and rely on the shim — see "The `delete[]` shape, and the
shim that recursed into itself" below for why that spell is not a
plain libc name.)

### `Int::Error`, `strtrim`, and the readers

`int.h` declares `static int Error;` and `INT.CPP` defines it — but only after
`tools/fix_template_specialization.py` adds the `template<>` prefix clang
requires, which is what got the file into the closure at all. The closure is now
16 translation units and the harness links the shipped definitions instead of
supplying its own, exactly as the `pk` harnesses now do.

`strtrim` lives in `MISCASM.CPP` as inline assembly; the Rust side carries the
port (leading and trailing `isspace`, which is what the ASM does) and the
harness supplies an equivalent C++ one so the reference links.

The differential harness (`cpp/harness/ini_diff.cpp`) walks every section and
every entry of a synthetic file that exercises all four value types
(int/hex/bool/string, plus `;` comments and blank lines) and of the real
`CONQUER.INI` / `REDALERT.INI` / `RULES.INI` bytes and the INI blocks inside
`SETUP.MIX`, compares `Save`'s output byte for byte, and checks `Clear` over
both a whole database and a single entry: 214 checks, 0 failures.

### The volatile head, or: a bug only the optimiser has

The INI closure's list destructors walk a linked list whose nodes are unlinked
*by the destructor that runs inside the loop*:

```rust
while GenericNode::Is_Valid(FirstNode.NextNode) { drop(Box::from_raw(FirstNode.NextNode)) }
```

That is what the original does, and it is correct -- as long as the head load is
re-evaluated each pass. The optimiser is free to hoist it out of the loop, and in
release it did: the same section was dropped twice and the C heap aborted with
`free(): double free detected`. The debug build passed, so the test looked green
in one profile and red in the other, and adding a `println!` made the release
build pass again -- the classic Heisenbug signature. The fix is a
`read_volatile` on the head, which states the invariant the loop depends on:
the load is not loop-invariant because the body mutates what it names. It is
recorded in `patch_ini_output.py`'s `split_list_delete`, and now `cargo test
--release` is part of the contract, because a bug that only the optimiser has is
invisible to a debug-only test run.

### The `delete[]` shape, and the shim that recursed into itself

cpp2rust lowers `delete[]` as
`Box::from_raw(slice::from_raw_parts_mut(p, malloc_usable_size(p) / n))`, and the
LZ and SHA closures keep that spelling. `cnc_support` provides the symbol, and
the first attempt to provide it kept the plain libc name with
`#[no_mangle]` -- which is the one thing that must not happen: the Rust
staticlib's definition then wins symbol resolution against libc's own, so the
shim's inner `#[link_name = "malloc_usable_size"]` binds **itself**, and every
`delete[]` path recurses until the stack overflows. The symptom is a hang, not a
failure: the compressor never returns, the differential harness never prints,
and the test that "was passing" was in fact not running at all -- those four
closures had not compiled since the plain name was introduced, so the hang only
became visible once the shim was fixed.

The fix is the same shape as every other shim: rename to `cnc_malloc_usable_size`
and let the normaliser rewrite the call sites (which it already did for new
translations), then update the four checked-in `generated.rs` files to match.
The lesson generalises: **a shim must never re-export a libc symbol it calls**,
or the call resolves to the shim.

### What the real `.INI` bytes found

Feeding the shipped `CONQUER.INI` / `REDALERT.INI` (and, at first, every MIX
block) to the harness found four more things, three of them in the translation
and one in the original:

* **`isspace` is not `is_ascii_whitespace`.** The shim's `cnc_isspace` used
  Rust's set, which leaves out the vertical tab (0x0B); C's `isspace` includes
  it. `strtrim` trims with `isspace`, so a line whose leading byte is 0x0B kept
  that byte in the translated reader and lost it in the original -- an entry
  name changed, and with it every later lookup. This is the same *class* of bug
  as the 32-bit `long` pin: a C library function whose contract the host's
  spelling does not reproduce. The fix is one `matches!` in the shim, and it
  applies to every closure that trims.
* **`Get_String`'s bytes are not UTF-8.** The wrapper built its return value
  with `String::from_utf8_lossy`, which rewrote every non-UTF-8 value byte as
  U+FFFD -- invisible on the game's own settings files and wrong for every
  byte-level comparison. The crate now exposes the raw-bytes spellings
  (`get_string_raw`, `get_entry_raw`, `entry_count_raw`, `section_present_raw`)
  and keeps the lossy ones as convenience, documented as lossy.
* **The harness's own straw must not share a class name with the module's.**
  `BufferStraw` derived from `Straw` in the harness has the *same mangled name*
  as `xstraw.cpp`'s `BufferStraw`, so the linker resolved the virtual call to
  the module's version: the reader read through a straw whose buffer pointer was
  the harness object's own fields. It "worked" for small buffers and corrupted
  the stack for large ones. Renaming the harness classes to `SampleStraw` /
  `SamplePipe` fixed it -- a lesson for every harness in the set.
* **The original's whitespace trim is an overlapping `strcpy`.** `strtrimcpp`
  does `strcpy(buffer, source)` with `source = buffer + k` to drop the leading
  whitespace, which is undefined behaviour. On this host glibc's vectorised
  copy reorders bytes in the middle of a long line, so a binary input makes the
  original produce a *different* string from the same bytes on every run. That
  is not a translation defect, and the harness says so: it only feeds the
  module INI text (`looks_like_ini`), which is the only thing the game ever
  feeds it. The `#if`-guarded `strtrim` the harness supplies spells the
  assembly's intent (an `isspace`-based trim), so the reference side is
  well-defined again.

## Case study: Buffer, and the allocation that must match its free

`REDALERT/BUFF.CPP` is the smallest class in the stream layer -- a pointer, a
size, and a flag saying whether the object owns the memory -- and it is the one
every other stream class allocates through. Nothing in it blocks translation:
no inheritance, no virtuals, no bitfields, no `function.h`. What it does have is
a pair that has to agree:

* the self-allocating constructor does `new char[size]`, and
* the copy assignment and `Reset` do `delete []`.

cpp2rust lowers the constructor as a **Rust** allocation
(`Vec::from_elem` + `mem::forget`) and the frees as **libc**-shaped ones
(`Box::from_raw(slice::from_raw_parts_mut(p, malloc_usable_size(p)/1))`).
`malloc_usable_size` reports the rounded-up size, so the `Box` carries a capacity
the allocation never had, and dropping it hands the Rust allocator a layout it
did not make: the process aborts with `free(): invalid pointer` rather than
failing a check. `tools/patch_buff_output.py` spells both frees as the
allocation they undo -- a `Box<[c_char]>` of the buffer's own `Size` -- and
asserts on the count, so a re-translation whose shape changed fails loudly. The
same shape appears in `CacheStraw`'s and `INIClass`'s buffers, and is fixed there
the same way.

Two more things this module teaches:

* **`operator =` is an entry point the normaliser drops.** The trait strip that
  removes `CopyConstructibleUnsafe` / `CopyAssignableUnsafe` /
  `DestructibleUnsafe` impls takes the *methods* with them, so the copy
  assignment and the destructor vanish from the translation. The patch re-emits
  `copy_assign` (and the wrapper re-emits the destructor as a `Drop` that calls
  the original's `Reset`), with assertions that both are present.
* **The original's self-assignment is a bug, and the translation reproduces
  it.** `if (buffer != this)` compares `BufferPtr` -- reached through
  `operator void *` -- against the object's address, so the two are never equal
  and the body always runs: `b = b` releases the buffer's own memory and leaves
  the object pointing at freed storage. The harness pins exactly that (pointer,
  size and validity survive; the bytes do not), because the alternative --
  "fixing" the comparison to a contents check -- would silently change
  behaviour the rest of the game depends on.

The differential harness (`cpp/harness/buff_diff.cpp`) covers every size from 0
to 256, the borrowed form over a caller's array (whose memory must survive both
`Reset` and destruction), the copy that borrows rather than owns, and the
assignment that releases what it owned: 153 checks, 0 failures.

## Case study: the shape buffer, and what "remaining" actually means

`REDALERT/SHAPE.CPP` is the C++ replacement for the `SHAPE.ASM` module: two
globals (`_ShapeBuffer`, `_ShapeBufferSize`) and the one setter
(`Set_Shape_Buffer`) that installs them. No header -- the declarations are
`extern "C"` in the `.cpp` itself and `conquer.cpp` reaches the globals directly
-- so the closure is one file and nothing else. It migrates in one pass, and its
differential harness (`cpp/harness/shape_diff.cpp`) compares each side against
the same input: both install the same pointer, both record the same size, both
see the bytes the other filled. 60 checks, 0 failures.

Its only real trap is the one every module in this tree has: `_ShapeBufferSize`
is a `long`, and the original is Win32 code. On x86_64 Linux `long` is 64 bits,
so the global would be twice the width the rest of the game was built against.
`tools/prepare_shape.py` pins it to `int32_t` and `tools/patch_shape_output.py`
asserts the pin survived (a store that widened back to `i64` fails the
translation rather than the test).

More importantly, finishing this module is when the survey stops being a
to-do list. The categoriser's "hybrid-ready" bucket counts files that **parse**
after the header shims; triaging the 57 that were left (the classifier's
`hybrid-ready` bucket, which `tools/gen_todo.py` asserts at 57 — REDALERT 52 +
TIBERIANDAWN 5) by what they actually
*depend on* is what says what is genuinely left:

| Blocked by | Modules (of the remaining 57) |
|---|---|
| `function.h` / the OO model | `aircraft`, `building`, `cell`, `display`, `factory`, `bdata`, `cdata`, and roughly 150 more |
| concrete inheritance | `expand` (`ListClass`), `cheklist` (`ListClass`), `cdfile` / `ccfile` / `edit` (`FileClass`) — `iconlist` is *not* here: it is compiled out |
| Windows GDI / COM / Winsock | `ccdde`/`dde` (Tiberian Dawn, `windows.h`), `connect`, `wspipx`/`wsproto`/`wspudp` — `bmp8`, `dibfile`, `dibutil` and the WOL layer are *not* here: they are compiled out or migrated; `cominit` and `dllinterfaceeditor` are migrated |
| DOS DPMI / Win16 | `combuf`, `mplib`, `mpmgrd`, `conquer` (the DOS bits), `dynavec` |
| assembly interfaces | `lcwuncmp`'s sibling routines (`getcpu` migrated as `cnc_getcpu`, its CPUID leaves ported) |
| vendor headers | `bench`/`mpu` (MPU-401 hardware MIDI) |
| shipped-source bugs | `wolstrng` (`lzwotraw` migrated as `cnc_lzwotraw`; its shipped defects are corrected in the extraction) |
| dead or trivial | `class` (comments only), `stub` (a `main()`), `_wsproto` (one global) |
| **migrated** | `ini`, `buff`, `shape`, `mixfile`, `packet`, `ramfile`, `bfiofile`, `xstraw`/`xpipe`, `bmp8`, `flasher`, `facing`, `fuse`, `intro` (Red Alert **and** Tiberian Dawn), `ipx95`, `face`, `door`, `coord`, `fly`, and the 39 before them |

So the honest count is the defined sentence, not a bare denominator: **389
migrated modules of 428 top-level translation units (271 Red Alert + 157
Tiberian Dawn); a further 66 shipped units sit in `WIN32LIB/` (58) or carry
mixed-case names (8): 52 of the WIN32LIB units now have `*_w32` crates, and
of the mixed-case units `MiscAsm` and `DLLInterfaceEditor` (both games) are
migrated, `DLLInterface` (both games) remains a wall, and `Shape` (both
games) is carried by `cnc_shape`** (67 before todo 7 deleted the stray probe
`REDALERT/ft.cpp`, one of the 9 mixed-case files), **and of the rest, none of
the remaining "hybrid-ready" ones is differential-testable without either the
heap-allocation closure (`function.h`) or an operating system this project
does not target.** (The 58 this paragraph previously paired with the bare
denominator is kept as the record of that turn; the current generator count
is `migrated-modules (denominator units with real migration evidence)`: 389
(490 crates including `cnc_support`, 39 of them denominator scaffolds and 61
migrated crates outside the denominator); `TODO.md` carries both figures the
same way.)

The full decomposition, read off the disk rather than asserted: **494 `.cpp`
files on disk (any case, any depth) = 428 top-level `.CPP` translation units +
58 `WIN32LIB/` units + 8 mixed-case top-level names** — the 66 the classifier's
`glob("*.CPP")` never sees, which is why the sentence above records them
instead of counting them into a bucket. (Before todo 7's deletion the same
decomposition was 495 = 428 + 58 + 9, with 67 never seen — the same
`REDALERT/ft.cpp` deletion the sentence above names.)

The bucket's own headline changed this turn, and not by migrating anything: the
classifier was wrong about six units, and correcting it moved them out of the
ready bucket entirely — `iconlist`, `rawolapi`, `wolapiob`, `woledit`, Red Alert's
`dde` and `ccdde` are compiled out behind a build symbol this build never defines
(see the case study above). What was 48 ready units is 45 (both tallies are that
turn's — superseded by `tools/gen_todo.py`'s `assert ready-units (per-row
ok-needs-header-closure): 42`; the classifier's `hybrid-ready` bucket is 57), of
which 39 are already
inside a crate. The 39+6 that remain are each blocked with the evidence recorded
in the table, and four of them (`stub.cpp`, `_wsproto.cpp`, `int.cpp`, `packet.cpp`
Red Alert) have nothing to migrate at all.

## Case study: MixFileClass, the closure that needed five Win32 pins

`REDALERT/MIXFILE.CPP` is the MIX archive reader -- the module every other one
reads its assets through. It is also the deepest closure translated so far (21
translation units: `mixfile.cpp` and `listnode.h`, the whole stream layer it
reads through, the public-key machinery it decodes encrypted indexes with, and
the POSIX file object its FileClass chain is replaced by), and the first one
where the *pre-pass* was not the hard part.

### The pre-pass

* **`function.h` and four DOS headers** went, with the ten symbols they supplied
  (`Force_CD_Available`, `Prog_End`, `Emergency_Exit`, `RunningAsDLL`) provided
  locally in `mixfileglobals.h`.
* **The file object is a template parameter**, and the shipped
  `MixFileClass<CCFileClass>` sits on top of a four-level FileClass chain
  (`RawFileClass -> BufferIOFileClass -> CDFileClass -> CCFileClass`) -- the
  concrete-inheritance blocker. The module reaches the file through exactly six
  members (`File_Name`, `Is_Open`, `Is_Available`, `Open`, `Read`, `Close`) plus
  `Seek`/`Bias`/`BiasStart`/`Error`, so it is instantiated over `FileStub`
  (`mixfilestub.h`), the POSIX equivalent of those members -- the same trimming
  the `xstraw` pre-passes apply to the `File` variants of the straw families.
* **Three one-bit flags** (`IsDigest`, `IsEncrypted`, `IsAllocated`) became
  masks over one byte: cpp2rust emits full-width fields in reverse order.
* **Five Win32 widths.** This is the closure that carries the CRC engine, the
  RNG, the SHA digest union, the `mp` engine's 32-bit `digit` and the blowfish
  tables in one translation unit set, so `prepare_mixfile.py` runs
  `prepare_pk_digits.py`, `prepare_sha.py`, `prepare_crc.py` and
  `prepare_random.py` over the closure's own copies -- with the same tools, and
  with an assertion that no `unsigned long`/`signed long` spelling survives
  anywhere. Without them the digest union is 40 bytes instead of 20 (and
  `Char[20]` and `Long[5]` no longer alias), the CRC engine accumulates in 64
  bits, and an encrypted index cannot be decoded at all.
* **`INT.CPP`'s four `bignum` statics** needed the `template<>` prefix clang
  requires -- the same MSVC-ism the `ini` and `pk` closures hit.

And then the real one. cpp2rust lowered the class with an **empty impl**: every
method dropped. The cause was the *base*: `Node<MixFileClass<T>>` is dependent
on the class's own template parameter, and cpp2rust cannot see through it. Two
compilers then disagree about the unlink call -- clang requires `this->Unlink()`
for a dependent base, and cpp2rust drops the whole class when given that
spelling. The module has exactly one specialisation, so the pre-pass
**de-templates it** (`MixFileClass<FileStub>` becomes a plain class) and the base
becomes `Node<MixFileClass>` -- non-dependent, the same shape the INI slice
already carries. With that, cpp2rust lowers all eleven methods.

### The pin that only the real files could teach

The legacy header is read as a 4-byte `alternate` prefix plus "the rest of
`FileHeader`", so the split lands on the real bytes only if `FileHeader` is
**6 bytes wide** -- which it is on the Win32 target the archives were written
for, and is *not* on x86_64, where the natural alignment of `long` inside the
struct makes it 8. Both sides read the size out of the padding and report a
nonsense data size for every file the game ships; nothing in the synthetic
vectors can see it, because a synthetic archive written with an 8-byte header
parses fine on both sides. The installed `SETUP.MIX` is the only witness:
`6 + 12 * count + size` equals the file length exactly, and the pre-pass pins
the struct with `#pragma pack(1)` (with `packed` on the translation side).

The companion mistake was in the stub: `RawFileClass::Bias(long)` accumulates
the bias *and positions the stream at it*, so a stub that only records the offset
leaves the cached data starting at the header instead of the data section. Both
sides are wrong together, which is why the differential harness is only half the
answer -- the other half is comparing `Cache`'s bytes against the file.

### The generated-code tail

What the translation still needed, all in `tools/patch_mixfile_output.py`:

* the base impl's braces, which `patch_pipe_dispatch.py`'s splice drops, and the
  dispatch shims for every segment the chain can ask for;
* the base's *data* -- cpp2rust flattens `Node<T>`'s methods onto the derived
  type but drops `GenericNode`'s fields with them (the LZW trap), so
  `NextNode`/`PrevNode` have to be hoisted back in and initialised by
  `construct`;
* the list's two sentinels, linked **in place**: the normaliser lowers a C++
  static as an `OnceLock` whose initialiser *returns* the value, so linking the
  sentinels inside that initialiser leaves them pointing into its own dead frame
  once the value is moved into the static. The accessors therefore link on their
  first use, once, against the static's own storage;
* `CryptRandom`, the seeded straw the encrypted-header path draws from, which
  the normaliser lowers to a static it never finishes; and
* the prefix casts cpp2rust spells `.cast_const()` and `(&mut x as *mut T)` --
  shapes the crate has no helper for.

### What the straw chain quietly lost, and the digest with it

Two dispatch gaps, both invisible until something hashes:

* cpp2rust lowers `straw->Get(...)` as `(*straw).Get(...)`, and the pointee type
  being `Straw` makes that the *base* implementation -- which forwards through
  `ChainTo` and reads nothing. Every base-pointer receiver in the closure goes
  through the dispatcher instead, which is the same move `patch_ini_output.py`
  makes for the reader's own straw argument.
* A zero-initialised segment has no dispatch tag at all, so the dispatcher reads
  the base's own arm. The `SHAStraw` the digest path builds on its own stack has
  no constructor for `patch_pipe_dispatch.py` to take the tag from, so its
  `set_kind_shim` is called at the declaration -- and the engine it embeds is
  *itself* constructed by that member's constructor, which cpp2rust dropped with
  the class: `SHAStraw()`'s only work is `SHAEngine()`'s, which loads SHA-1's
  five initial accumulator vectors. Without that initialisation the digest is
  hashed into a zeroed accumulator, and the archive fails its own digest check
  -- on data that reads perfectly.

### The two traps the crate carries into release

* **The CRC engine's accumulator** is 32-bit MSVC arithmetic, which wraps on
  every second word. cpp2rust spells the sum plainly, so a Rust debug build
  panics with "attempt to add with overflow" and a release build is a trap in
  the making; `patch_crc_output.py` fixes the same thing for the crate that
  carries `CRCEngine` on its own, and this closure gets the same treatment.
* **Every `delete[]` spells its allocation.** cpp2rust lowers a `delete[]`
  through `malloc_usable_size(...) / size_of::<()>()` -- and `size_of::<()>()`
  is zero, so the free divides by zero and aborts in a panic it cannot unwind.
  The archive's arrays are allocated with known lengths (`new char[DataSize]`
  for the data block, `new SubBlock[Count]` for the index), so both are
  reclaimed as slices of exactly that length.

### The result

`cpp/harness/mixfile_diff.cpp` builds archives byte for byte -- in both formats,
with known names, with and without a digest -- and reads the installed game's
own three `SETUP.MIX` files through both sides, comparing the header, the index,
`Offset` (the binary search and the pointer it hands back), `Cache` and the
cached bytes. **1,005 checks, 0 failures.**

The flags, the count, the sizes and the cached block are private in the shipped
class and are exactly what the Rust side exposes, so that translation unit
compiles the closure with the access specifier lifted: it changes neither the
layout nor the mangling, and only that unit sees it.


## Case study: PacketClass, the module the field crate was migrated without

`TIBERIANDAWN/PACKET.CPP` is `PacketClass`: a linked list of `FieldClass`
entries with a four-byte header, serialised to (and parsed back from) the
network order the game's comms API speaks. `cnc_field` was migrated with a note
that said "`PacketClass` is *not* here: the shipped source compiles the whole of
`REDALERT/PACKET.CPP` out with `#if (0)`, so there is nothing to migrate of the
list that holds these fields" — which is true of the *Red Alert* copy and false
of the *Tiberian Dawn* one. The TD copy is live code, and it is the last unit in
the survey's "hybrid-ready" bucket that a translation could reach: its class has
no inheritance, no virtuals and no bitfields, and the only platform dependency
it has is the byte-order convention its wire format is spelled with.

So the closure is four files (`packet.cpp`/`packet.h` plus the `field` closure
they walk into), and the pre-pass does to them what the wire modules already
needed:

* `<winsock.h>` is routed at `<arpa/inet.h>`, the same move the field crate
  makes — the four byte-order helpers mean the same thing under both;
* **every** `long` spelling is pinned to 32 bits, including the cast spellings
  (`(long *)`). That last one is a lesson of its own: pinning the *declaration*
  and leaving the *cast* unpinned makes the getter read eight bytes out of the
  four-byte block the constructor allocated — and the value comes back with half
  the word missing. Pinning only the declarations also leaves `Add_Field`'s
  `new FieldClass(field, data)` ambiguous between the `int` and the `unsigned`
  overloads, because `int32_t` is `int` here and the original's exact match was
  `long`;
* MSVC's `min` macro is replaced with the crate's own spelling, because
  `Get_Field(id, void *, int &)` copies `cnc_min(field->Size, length)` bytes —
  one `unsigned short` and one `int`, which is why `std::min` is not an answer;
* the field's member set is published, because the packet reaches `Next`,
  `Data`, `Size` and `ID` through its friendship, and the flattening translation
  cannot honour a name. Access is not layout, so the wire is unchanged.

And what the translation needed was the second of the four non-obvious hazards:
**every typed access of one-byte-aligned memory goes through
`read_unaligned`/`write_unaligned`**. The wire buffer belongs to the caller and
the field's value block is a `new char[Size]`, so a `*(curbuf as *mut u16)` or a
`*((*field).Data as *mut i32)` is a typed dereference of memory whose alignment
is one byte. x86 tolerates it, and the debug build's precondition check does
not.

### The property the shipped code hides

`Add_Field` **prepends** — `field->Next = Head; Head = field` — and the class's
own comment says "the field is just a big linked list [so] it makes no
difference which end we add a member to". The wire disagrees. A packet built
with `B`, `A` serialises as `A`, `B`, and the parse (which prepends too)
reverses it back. That is the shipped behaviour, and the harness pins it: the
two sides are compared over the same wire form byte for byte, so a side that
appended instead would produce the same field count with different bytes.

The second property is a cap: a chunk field's recorded size is an `unsigned
short`, so the wire format cannot carry more than 65535 bytes of payload. Both
are now pinned by the Rust-side tests as well as the differential harness —
**133 checks, 0 failures**.

## Case study: RAMFileClass, and the prediction that was wrong

`REDALERT/RAMFILE.CPP` is a file object whose storage is a caller-owned buffer
instead of a disk: the same twelve members `RawFileClass` has, over memory the
caller supplies. It is the last unit in the survey's ready bucket that needed
nothing but a pre-pass, and the pre-pass is one line — but the *evidence* behind
that line overturns a prediction in `translation-feasibility.md`, which is why
this is worth a case study.

`wwfile.h`'s `FileClass` is a **pure abstract base with no data members**: six
pure virtuals, three with default bodies, no state. The feasibility note records
that shape as the easy one. Measured, in the order it was tried:

| Shape | Result |
|---|---|
| `class RAMFileClass : public FileClass` as shipped | constructor and destructor lower; **all twelve method bodies dropped** |
| base dropped, members still `virtual` | the same — all twelve dropped |
| base dropped, `virtual` dropped | **all twelve lower**: 19 functions instead of 3 |

So the class is **de-virtualised**. That is the same shape of trim the `xstraw`
pre-passes apply to the `File` variants and `prepare_ini.py` applies to the file
overloads: remove the interface the translation cannot carry, keep the module's
own logic. What goes is the ABC's *dispatch* — and the ABC has no state, so no
behaviour of this module depends on it. The differential harness compiles the
identical header on the C++ side, which is what makes it a fair comparison.

Two shipped surprises the tests had to pin rather than assume, because both
look like translation bugs and are not:

* `Seek` returns the offset unchanged when the file is not open — a seek on a
  closed file is a no-op, not a clamp;
* a `Read` on a closed file **opens it, reads from zero, and closes it again**,
  and `Open` resets the position — so two transient reads return the same bytes
  rather than successive ones. `Open(char const *, int)` likewise discards its
  argument and delegates to the access form.

The `delete[]` shape is the one the whole stream layer now carries: the
constructor allocates `new char[len]`, and the free spells that same `MaxLength`.
The crate is a `FileClass` implementation with no file in it, which is also why
`Get_CPU_Type`'s sibling `getcpu.cpp` — a wrapper around three MASM globals —
stays out of reach: there is no assembler on this host for `cpuid.asm`, so
there is no reference to differentially test against.

## Case study: BufferIOFileClass, and the base that had to come along

`REDALERT/BFIOFILE.CPP` is a buffered file object: it caches part of a disk file
in RAM and commits the changes on `Close`. Its own logic is complete, and it is
the last unit in the survey's ready bucket -- but it is also the one that forced
a second correction to the feasibility note, because of *how* it is written
rather than *what* it does.

Seven of its methods are qualified base calls: `RawFileClass::Open`,
`RawFileClass::Read`, `RawFileClass::Seek`, `RawFileClass::Write`,
`RawFileClass::Close`, `RawFileClass::Set_Name`, `RawFileClass::Is_Available`.
Those reach the disk, and their bodies live in `RAWFILE.CPP` over the DOS file
API. Measured, in the order the attempts were made:

| Shape of `bfiofile.cpp` | Result |
|---|---|
| shipped, `class BufferIOFileClass : public RawFileClass` | the module's 14 methods lower; `RawFileClass`'s 21 do not, because they are in another unit, and `RawFileClass::Open_13(this, ...)` points at a definition that does not exist |
| `rawfile.h` routed at a POSIX stub whose members are `virtual` | the same -- a virtual base member declared without a body is not emitted, and 7 call sites are left dangling |
| the stub's members **non-virtual and inline** | all 35 lower: 21 into `impl RawFileClass`, 14 into `impl BufferIOFileClass`, and the qualified calls keep their `RawFileClass::X(this, ...)` spelling |

So `bfiostub.h` spells `RawFileClass` over stdio, member for member, from
`RAWFILE.CPP`'s non-WIN32 branches -- the same trimming `mixfilestub.h` applies
to the archive reader. That is **the** property that made it work: a non-virtual
inline base member is emitted into `impl RawFileClass` *and* its call sites keep
the base's spelling, so the qualified (non-virtual) dispatch the C++ makes is
the dispatch Rust makes. What is left in a *virtual* base member declared without
a body is a dangling call, which is the shape `cnc_ramfile` had already hit one
level up.

Two things the patch then has to do, both of them consequences of the flatten:

* **The base's fields are hoisted to the derived's offset zero.** The qualified
  calls reinterpret a `*mut BufferIOFileClass` as a `*mut RawFileClass`, which
  is sound only when the base's six fields sit at the derived's front in the
  same order -- exactly what C++'s single inheritance gives, and what a
  `#[repr(C)]` struct declaring them first gives.
* **`delete[]` spells its allocation.** `Cache` allocates
  `new char[BufferSize]`, and cpp2rust's free divides `malloc_usable_size` by
  `size_of::<()>()` -- which is zero. The object's own `BufferSize` is the count.

Three shipped surprises the tests pin rather than assume, each of which looks
like a translation bug and is not:

* `Seek` inside the buffer clamps `FilePos` to `FileSize`, so a seek from the
  end never goes past the last byte -- while the unbuffered path hands the
  position to the raw file, which does not clamp;
* `Is_Available` is unconditionally true while a buffer is in use: the object
  reports itself available before anything has been read from disk;
* `Cache` sets `IsAllocated` **even when the caller supplied the buffer**, so
  `Free` then `delete[]`s a pointer the caller owns. The differential harness
  therefore never supplies a pointer, and both halves would abort identically
  if it did -- which is not an observable.

And one stub deviation, documented rather than hidden: the shipped DOS write is
unbuffered, so the bytes are on the media when the call returns. stdio's
`fwrite` only stages them, and the difference is observable -- through any other
handle, and through the probe opens `Is_Available` and `Size` make. The stub
flushes after its write loop, which is the one place it adds to what the shipped
code did. `Raw_Seek` also guards the closed handle: the shipped `-1` handle
makes `lseek` fail and report, where stdio's `fseek` would reach a null stream.

## Case study: BufferStraw/FileStraw, and the E0038 blocker reopened

``REDALERT/XSTRAW.CPP`` and ``REDALERT/XPIPE.CPP`` are four classes: a
``BufferStraw``/``BufferPipe`` over an in-memory ``Buffer``, and a
``FileStraw``/``FilePipe`` over a ``FileClass``. The ``Buffer`` halves were
already inside every straw/pipe closure in this repository; the ``File`` halves
were dropped, because ``wwfile.h``'s ``FileClass`` is a pure abstract base with
no bodies anywhere in the closure. That was **E0038, the original blocker**,
recorded in the feasibility note as the case that flattens when it does not.

``cnc_ramfile`` and ``cnc_bfiofile`` both turned on one property, and this unit
confirms it on the third shape:

**A base member whose body is in the translation unit is emitted. One that is
not leaves its call sites dangling.**

| Shape of ``FileClass`` | Result |
|---|---|
| shipped, pure virtuals, no bodies | the module's four classes lower; the base's 15 members do not, and every ``FileClass::Is_Open(...)`` / ``FileClass::Open_9(...)`` call points at a definition that does not exist |
| routed at ``xstub.h``, non-virtual inline | all 51 lower |

So ``xstub.h`` spells ``FileClass`` over stdio, member for member from
``RawFileClass``'s six file members -- the same trimming ``mixfilestub.h``
applies to the archive reader, ``bfiostub.h`` to the buffered file object, and
``cnc_ramfile``'s de-virtualisation to the ABC itself. What makes it work is that
the members are **non-virtual**: a virtual base member declared without a body
is not emitted at all, whereas a non-virtual inline one is emitted into the
base's own impl *and* its call sites keep a spelling that resolves.

Two shipped behaviours the tests pin rather than assume, both of them the
opposite of the natural reading:

* ``FileStraw::Get`` opens the file, reads, and **never closes it**. The
  ``HasOpened`` flag records that this object is the one that opened it, and only
  the destructor acts on it -- so a straw over a file the caller opened leaves
  that handle alone.
* ``FilePipe::Put`` on a closed file opens it for writing and leaves it open;
  only ``End`` and the destructor release a handle ``Put`` opened.

And one the harness has to *avoid*: ``BufferStraw::Get`` clamps ``len`` only
when ``Get_Size()`` is non-zero, so a zero-length buffer reads ``slen`` bytes
out of it. That over-read aborts the process in both languages, which makes it
unobservable by a differential test rather than safely pinnable.

## Case study: BMP8, and the module that does not compile

``REDALERT/BMP8.CPP`` is an 8-bit BMP loader. It reads the file header, the info
header, the colour table and the pixel bytes, builds a ``LOGPALETTE`` from the
colour table, and hands the lot to ``CreateDIBitmap``. The reading and the
palette transform are the module; everything after ``GetDC`` is the Windows GDI,
which is the GDI blocker the disposition records.

``mixfilestub.h`` set the shape of the fix: the archive reader's own parsing is
the module, the file object it is instantiated over is a stub, and the harness
compares the module. The same split applies here. ``bmp8stub.h`` spells that GDI
surface over stdio and a *recorder*:

* ``ReadFile`` records every request and the bytes that came back, which is the
  whole parse in order — the 14-byte file header, the 40-byte info header, the
  1024-byte colour table, then the pixels;
* ``CreatePalette`` records the 256 entries it was handed;
* ``CreateDIBitmap`` records the ``BITMAPINFOHEADER``.

Both halves compile the same extraction, so what is compared is ``BMP8::Init``'s
own logic, with the GDI surface shared. That is the same trimming the ``x``
variants and every file-object stub in this repository apply, and it is the only
honest reading of a module whose second half exists to paint a window.

**Two things had to be measured rather than assumed, and one is a defect in the
shipped source.**

``BITMAPFILEHEADER`` is 14 bytes wide and ``BITMAPINFOHEADER`` 40, and
``bfOffBits`` sits at offset 10. A ``#[repr(C)]`` Rust struct gives 16 and 12, so
``ReadFile`` asks for the wrong count and reads every field from the wrong
offset — the loader then reports ``biWidth`` as 131072 and ``biBitCount`` as 0.
``bmp8stub.h`` carries ``#pragma pack(1)`` and ``patch_bmp8_output.py`` spells
``#[repr(C, packed)]`` to match, which is the same lesson ``cnc_packet``'s
unaligned accesses teach from the other direction.

``~BMP8`` spells ``hBitmap``, but the class declares ``hBMP``. **The shipped file
does not compile at all.** The pre-pass corrects it, both halves of the harness
compile the same corrected file, and the correction changes no behaviour — but it
is a deviation from the shipped source and it is recorded as one, here and in the
disposition table, the way ``lzwotraw``'s non-compiling is.

``drawBmp`` is GDI end to end — ``InvalidateRect``, ``BeginPaint``,
``CreateCompatibleDC``, ``GetObject``, ``StretchBlt`` — and with the surface
recorded there is nothing left of it to compare, so it is cut.

The shipped surprise the tests pin rather than assume is the palette's channel
order. The module reads the colour table's four bytes per entry in order and names
them ``peRed``, ``peGreen``, ``peBlue``, ``peFlags`` — but an ``RGBQUAD``'s first
field is ``rgbBlue`` and its third is ``rgbRed``. So the palette's red and blue
are swapped relative to the file. Both halves do it, the comparison holds, and a
translation that "fixed" it would fail the differential.

## Case study: the classifier that was wrong about six units

The survey's ``tools/categorize_modules.py`` said every file not inside an
``#if (0)`` was a translation candidate. That was wrong, and the way it was wrong
mattered: **a body wrapped in a build symbol this build never defines dies exactly
like an ``#if (0)`` one**, and the classifier only knew about the literal.

The measured effect, file by file, was not small. ``iconlist.cpp`` is 907 lines,
``rawolapi.cpp`` 2,099, ``wolapiob.cpp`` 3,433 — and every one of them, plus
``woledit.cpp``, Red Alert's ``dde.cpp`` and ``ccdde.cpp``, ``preprocesses to zero
non-blank lines`` under the bare protocol flags (`-DTRUE_FALSE_DEFINED` alone;
the zero is real, but the shipped flags define ``WIN32`` on the command line and
flip ``dde``/``ccdde`` — see the GAP-10 verdict at the disposition table)::

    $ clang++ -x c++ -std=gnu++14 -E -DTRUE_FALSE_DEFINED -P ICONLIST.CPP | grep -cvE '^s*$'
    0

The guards that kill them are of two kinds, and the difference is the reason the
classifier cannot simply list them:

* ``WOLAPI_INTEGRATION`` is defined **nowhere in the tree** — not a header, not a
  makefile, not a project file. Six units are wrapped in it from their first
  conditional to their last, with no ``#else`` to fall back on.
* ``WIN32`` *is* defined, but the audit's premise — "only inside
  ``WIN32LIB/RAWFILE.H`` and ``WIN32LIB/MODEMREG.H``, and no game ``.CPP``
  includes either" — was tested and corrected by measurement (GAP-10, see the
  verdict at the disposition table): the whole-tree grep finds live
  ``#define WIN32`` in eight places, ``WIN32LIB/RAWFILE.H:42``,
  ``WIN32LIB/TIMER.H:39``, ``WIN32LIB/wwstd.h:46``, ``WIN32LIB/MODEMREG.H:18``
  (Red Alert; Tiberian Dawn's ``WIN32LIB`` twins the first, second and fourth)
  plus, outside ``WIN32LIB/``, the unconditional
  ``TIBERIANDAWN/REAL.H:124`` — which no source file ``#include``s at all (it
  appears only as a ``ClInclude`` project entry). The WIN32LIB defines are all
  ``#ifndef WIN32`` fallbacks, so under the bare protocol flags the symbol is
  indeed out of reach of the units that guard on it — but the shipped
  ``.vcxproj`` defines ``WIN32`` on the command line, and that is what makes
  the guarded units live in the shipped build.

The set of never-defined symbols is *configuration-dependent* — ``ENGLISH``,
``FRENCH`` and ``GERMAN`` are language selections, ``MCIMPEG`` and ``DVD`` are
feature switches — so enumerating them by hand both over- and under-claims. The
classifier therefore stopped guessing: it keeps its cheap ``#if (0)`` pass and puts
every file that pass leaves standing to the **preprocessor**, which is the only
thing that can answer the question. A file is dead when nothing survives
preprocessing; a file the preprocessor cannot answer for is reported "undecided"
rather than forced either way.

Two host artefacts had to be got out of the way first, and both were found by the
disagreement check rather than by reasoning:

* **The case-sensitive filesystem.** ``MPU.CPP`` says ``#include "mpu.h"`` and the
  file on disk is ``MPU.H``. clang on Linux cannot resolve that, so every file
  reaching for its own header fails to preprocess in the original tree — nineteen
  of them, which is an artefact of this host rather than an answer about the code.
  The check runs in ``/tmp/opencode/cnc/{ra,td}``, the lowercased shadow tree
  ``tools/prepare_source.py`` already makes and the extractions are built from.
* **A failed preprocessor run is not a verdict.** A file whose header clang cannot
  find even in the shadow tree answers "undecided", which is reported as such.

The result, verified rather than asserted — every file both the tool and the
preprocessor could answer:

    428 files checked, 0 disagreements

And the bucket itself shrank from 48 "needs header closure" units to **45**
(both tallies are that turn's — superseded by `tools/gen_todo.py`'s `assert
ready-units (per-row ok-needs-header-closure): 42`; the classifier's
`hybrid-ready` bucket is 57): six
left it, all compiled out, none of them migratable and none of them worth another
attempt. The remaining 45 include 39 already inside a crate; the unmigrated ones
are each blocked with the evidence recorded in the table above.

## Case study: FlasherClass, the first `function.h` unit

``REDALERT/FLASHER.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model and that accounts for 159 of the Red Alert files this
repository has not migrated (the 168 was a stale tally — superseded by
`tools/gen_todo.py`'s `assert verdict blocked: includes function.h: 277
(REDALERT 159 + TIBERIANDAWN 118)`). It migrates anyway, because the umbrella turned out
to be doing less for it than the survey recorded.

Measured, not assumed: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped
file, the unit is 31 live lines whose only external names are ``HOUSE_COUNT`` and
``NoInitClass``. ``MonoClass``, which ``Debug_Dump`` needs, sits behind
``#ifdef CHEAT_KEYS`` -- and **that symbol is defined nowhere in the tree**, not a
header and not a project setting, so ``Debug_Dump`` never reaches the translation
unit at all. ``FlasherClass(NoInitClass const &)`` is declared *and* given an
empty body in the header, so nothing is lost there either.

So the closure is three symbols and the module is pure logic:

| What the umbrella did | Who does it now |
|---|---|
| carried the module's own header, which `flasher.cpp` never names | the `#include "flasher.h"` in the replacement |
| supplied `HOUSE_COUNT` | `flasherstub.h`, spelled 20 -- measured by walking `Defines.H`'s `HousesType` enum, not guessed |
| supplied `NoInitClass` | `flasherstub.h`, from `FTIMER.H`'s `struct NoInitClass` |
| supplied `MonoClass` | nothing -- the `CHEAT_KEYS` block is dead |

**This is the template for the rest of the bucket**, and it is not a claim that
the other 167 are the same: most of them genuinely need the object model. What it
establishes is the *test* -- preprocess the file and see what survives -- and
`tools/prepare_flasher.py` runs exactly that check, refusing a translation whose
`MonoClass` or `Debug_Dump` has reached the unit.

Two things the patch asserts rather than trusts:

* ``HOUSE_COUNT`` is baked into the array bound and both loops as 20. A wrong
  number changes every answer the module gives, so the patch refuses a
  translation that spells anything else -- and the harness checks the two sides
  agree on the constant before it compares any behaviour.
* The shipped ``Process`` sets ``IsBlushing`` on the odd ticks *after* the
  decrement, so a complete run always ends on the decrement to zero and the flag
  is always clear at the end. That is not what a "parity of the starting count"
  reading predicts, which is why the Rust tests walk the ticks rather than
  jumping to the end.

## Case study: FacingClass, and the name with no shipped source

``REDALERT/FACING.CPP`` includes ``function.h`` and migrates for the same reason
``FLASHER.CPP`` did -- measured, the umbrella was supplying far less than the
survey recorded. After ``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file
the unit is 40 live lines whose only external names are ``DirType``, ``Facing32``,
``min``, ``ABS`` and ``NoInitClass``. Four of the five are spelled from headers
that *are* in the tree:

| Name | Where its shipped spelling comes from |
|---|---|
| ``DirType`` and its four arithmetic operators | ``FACE.H``, verbatim |
| ``Facing32[256]`` | ``CONST.CPP``'s live table, verbatim -- the one under the "3D-Studio compensating factor" comment, not the one inside ``#ifdef OBSOLETE`` |
| ``min`` | ``JSHELL.H``'s ``template<class T> inline T min``, verbatim. The header itself cannot be included, because it reaches ``<windows.h>`` through ``key.h`` |
| ``NoInitClass`` | ``FTIMER.H``, verbatim |

**``ABS`` is the exception, and the exception is the point.**

It is defined nowhere in the tree -- not a header, not a ``.CPP``, not a makefile,
not a project file. It reaches this translation unit only through ``<wwlib32.h>``,
the vendor library that is not in the tree and not on disk. So ``facingstub.h``
spells it as the two-line macro its one use site has to mean::

    #define ABS(x) (((x) < 0) ? -(x) : (x))

That is a **deviation**, and it is disclosed rather than hidden -- here, in
``facingstub.h``'s preamble, in ``prepare_flasher``-style assertions, and in the
disposition table. What it means for the evidence is worth stating precisely: both
halves of the differential harness compile the same spelling, so the comparison
proves ``FacingClass``'s own logic -- the turn arithmetic, the clamp, the
redraw report -- against a shared helper. It does **not** prove the helper,
because there is no shipped helper to prove it against. Any future reader who
finds ``wwlib32.h`` should diff the macro against it and re-run the harness.

Two further traps this unit set, both found by measurement rather than reasoning:

* ``Defines.H`` also has a ``DirType`` -- but inside ``#ifdef NEVER``, which is
  nothing defines. The live one is ``FACE.H``'s, and using the dead one would
  have silently changed the enumerator values.
* ``Rotation_Adjust`` reports a **redraw**, not a rotation: it is true when the
  32-valued facing the step produced differs from the one it started with.
  ``Facing32`` maps whole runs of facings onto one 32-value -- the first run is
  facings 0 through 4 -- so a step inside a run reports false even though the
  facing changed. The Rust tests pin that, and the differential walks a whole turn
  through the north boundary, where the ``DirType`` wrap bites.

## Case study: FuseClass, and the closure that brought the assembler with it

``REDALERT/FUSE.CPP`` includes ``function.h`` and migrates for the same reason the
last two did -- measured, the umbrella was supplying nine names rather than the
object model. After ``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file the
unit is 46 live lines whose only external names are ``COORDINATE``, ``Distance``,
``max``, ``min``, ``ICON_LEPTON_W``, ``Coord_X``, ``Coord_Y``, ``NoInitClass``,
``FileClass`` and the ``LEPTON``/``COORD_COMPOSITE`` type spellings.

| Name | Where its shipped spelling comes from |
|---|---|
| ``COORDINATE`` | ``DEFINES.H`` -- and **pinned to 32 bits**, because Win32's ``unsigned long`` is 32 and this host's is 64 |
| ``LEPTON``, ``LEPTON_COMPOSITE``, ``COORD_COMPOSITE`` | ``DEFINES.H``, verbatim |
| ``Coord_X``, ``Coord_Y`` | ``INLINE.H``'s one-liners, verbatim |
| ``Distance(COORDINATE, COORDINATE)`` | ``COORD.CPP``'s live body, verbatim |
| ``max``, ``min`` | ``JSHELL.H``'s templates, verbatim |
| ``ICON_LEPTON_W`` | ``DISPLAY.H``'s, verbatim (a macro, so it is checked in the source rather than the preprocessed output) |
| ``NoInitClass`` | ``FTIMER.H``'s, verbatim |
| ``FileClass`` | the E0038 blocker, spelled non-virtual and inline over stdio as ``xstub.h`` spells it |

**The one that earns this a case study is ``Distance``, because of what it drags
along.** It lives in ``COORD.CPP``, and the *rest* of that file -- ``Move_Point``,
``calcx``, ``calcy`` -- is raw MSVC ``__asm``. clang rejects the syntax outright::

    $ clang++ -x c++ -std=gnu++14 -fms-extensions -c asmtest.cpp
    error: expected '}'
        int f(int a, int b) { __asm { movzx eax, a; imul b } }

So the closure is built from the one function the shipped tree still compiles, and
the assembler half is left alone. That is the same evidence-backed refusal
``getcpu.cpp``'s MASM gets, and it is why ``FLY.CPP`` -- the smaller unit I tried
first, at 28 live lines -- is **blocked**: its closure is ``Coord_Move`` →
``Move_Point`` → ``calcx``/``calcy``, and every route through it reaches the
assembler. The smaller unit was not the reachable one, and measuring both is what
established that.

**``COORDINATE``'s width is the other half of the lesson.** The shipped
``DEFINES.H`` spells it ``unsigned long``, which is the Win32 32-bit long and 64-bit
on this host. ``COORD_COMPOSITE`` is a union of the coordinate and ``X``/``Y``
lepton composities -- ``X`` at offset 0, ``Y`` at offset 2 -- so an unpinned
coordinate puts every ``Coord_X`` read in the wrong half and the distance
arithmetic comes out silently wrong. ``patch_fuse_output.py`` refuses a translation
that has not pinned it, and the harness compares the two halves' splits of every
coordinate before comparing any behaviour.

Three of ``Fuse_Checkup``'s rules are the opposite of the natural reading, and all
three were learned by reading it rather than guessing:

* **An unarmed fuse reports true.** With ``Timer`` at zero the ``!Timer`` guard
  fires on the very first checkup -- a fuse that was never armed is a fuse that
  has already gone off.
* **The frame that exhausts arming returns false.** The ``if (Arming) { Arming--;
  }`` branch has no tests in it, so the exhaustion frame itself does nothing else;
  the closeness test runs on the frame *after*.
* **The closeness test fires when the distance is *larger* than the one last
  recorded.** ``proximity > Proximity``, both under ``ICON_LEPTON_W``: a target
  that was right on top of the fuse and has moved to within an icon width is a
  passed-by detection, not an approach one.

The harness observes the two halves through ``Fuse_Write`` -- the module's own
serialisation of all four fields, in order, at their shipped widths -- rather than
by reading fields that are private in the shipped header. Two separate file
objects, one per half: a shared handle would compare the module against itself.

## Case study: DOOR.CPP, and the header that does not compile

``REDALERT/DOOR.CPP`` was the next-largest ``function.h``-blocked candidate after
``FUSE.CPP``: 63 live lines, whose only class is its own ``DoorClass``. The
measurement said the closure was three symbols -- ``DoorClass``, the four
``IS_*`` states, and the ``StageClass`` member that drives them. ``StageClass``
looked like the easy part: its four members are all inline in ``STAGE.H``.

It is not, and the reason is the second independent finding this recipe has
produced about *why* a module is unreachable.

``StageClass`` holds a ``CDTimerClass<BasicTimerClass<FrameTimerClass>>``, and
``FTIMER.H`` -- the header that declares it -- **does not compile**::

    $ clang++ -std=gnu++14 -fms-extensions -c door.cpp
    ftimer.h:317:6: error: use of undeclared identifier 'Started'
      317 |         if (Started != 0xFFFFFFFFU) {

19 errors, and every one is the same defect. ``Started`` is declared at
``FTIMER.H:120``, in ``BasicTimerClass<T>``; ``TTimerClass<T>::Value`` reaches it
at line 317 **unqualified**. A dependent base-class member has to be qualified
(``BasicTimerClass<T>::Started``) or reached through ``this->``, and no
conforming compiler accepts it. The shipped tree gets away with it the same way
``fly.cpp`` gets away with its assembler: the compilers it was built with were
more permissive than the ones here.

The distribution of those 19 errors is the point:

| File | Errors |
|---|---|
| ``ftimer.h`` | 18 |
| ``jshell.h`` | 1 |
| ``door.cpp`` | 0 |
| ``door.h`` | 0 |
| ``stage.h`` | 0 |
| ``face.h`` | 0 |

The module is fine. Everything the module itself touches is fine. The header its
timer member needs is not, and that is upstream of the translation step -- there
is no pre-pass that fixes it, because the fix would be rewriting a vendor
header's templates rather than removing an interface the translation cannot
carry.

The second half of the blocker is what rules it out even if that were allowed:
**there is no ``FTIMER.CPP`` in the tree.** ``CDTimerClass``'s six bodies --
``Value``, both conversion operators, ``Stop``, ``Start``, ``Is_Active`` -- are
declared at ``FTIMER.H:460`` onward and defined nowhere, and there are no prebuilt
objects either. ``StageClass::Set_Rate`` does ``Timer = rate``, which needs the
``unsigned long`` converting constructor, which has no body. So the class the
module's logic rests on has no implementation in the tree at all -- there is no
shipped source to spell from, which is the difference between this and
``bfiostub.h``, where the base's bodies were in ``RAWFILE.CPP`` and could be
carried over verbatim.

The two candidates I measured after it, both blocked:

* ``tracker.cpp`` -- 55 live lines, every one walking ``Houses``, ``Teams``,
  ``TeamTypes``, ``Units``, ``Vessels``, ``Aircraft``, ``Buildings``,
  ``Bullets``, ``Infantry``, ``Animations``. The object model itself.
* ``turret.cpp`` -- 10 live lines and three constructors, two empty, but the
  third delegates to ``DriveClass(classid, house)``, and ``DriveClass`` is the
  base ``FlyClass`` stands on -- so it reaches ``calcx``/``calcy`` by the same
  route ``fly.cpp`` does.

## Case study: Choose_Side, the smallest closure — and the measurement that found it

The last turn recorded blockers for the four ``function.h``-blocked units I had
*tried*, and then said the reachable candidates were exhausted. That was not
established by the evidence: I had measured four units out of 286 (the tally
then — superseded by `tools/gen_todo.py`'s `assert verdict blocked: includes
function.h: 277 (REDALERT 159 + TIBERIANDAWN 118)`).

So this turn ran the measurement across **all** of them, under the game's own
flags, and listed the classes each unit's surviving code actually references::

    $ for f in $(grep -l '#include\s*"function\.h"' *.CPP); do
        n=$(clang++ -E -DTRUE_FALSE_DEFINED -P $f | grep -cvE '^s*$')
        cls=$(clang++ -E -DTRUE_FALSE_DEFINED -P $f | grep -oE '\b[A-Z][A-Za-z_0-9]*::' | sort -u)
        echo "$f $n $cls"
      done

The result is the survey the bucket was missing, and it found five units the four
I had tried did not cover:

| Unit | Live lines | Classes referenced |
|---|---|---|
| ``ccmpath.cpp`` | 16 | *(none)* |
| ``intro.cpp`` | 4 | *(none)* |
| ``udpaddr.cpp`` | 4 | *(none)* |
| ``nulldlg.cpp`` | 1 | *(none)* |
| ``debug.cpp`` | 2 | *(none — a `typedef`)* |

``intro.cpp`` migrated. Its closure is two symbols and its body is one
assignment::

    void Choose_Side(void)
    {
     Whom = HOUSE_GOOD;
    }

``HousesType`` is ``DEFINES.H``'s enum and ``Whom`` is ``EXTERNS.H``'s ``extern``.
Both are spelled verbatim from headers that are in the tree — the fourth
``function.h`` unit, and the smallest closure the recipe has found.

**What makes this unit interesting is not its logic but which of its constants
the module's correctness rests on.** ``HOUSE_GOOD`` is 8, and the only way to
know that is to walk ``Defines.H``'s ``HousesType``: ``HOUSE_NONE`` is ``-1`` and
the eight enumerators before ``HOUSE_GOOD`` are therefore ``0`` through ``7``. The
whole module is ``Whom = HOUSE_GOOD``, so the constant *is* the behaviour — a value
off by one would assign a different house and nothing else in the diff would
notice. ``patch_intro_output.py`` refuses a translation that spells anything else,
and the harness checks the two sides agree on ``HOUSE_GOOD`` and ``HOUSE_COUNT``
before comparing any behaviour.

``Whom`` is the game's own process-wide global — ``CONQUER.CPP`` and ``EVENT.CPP``
read and write it — so the translation has to land in the same place the game
reads, and the Rust tests serialise on it the way ``cnc_bmp8`` serialises on its
recorder.

The other four measured units, and why each needs more than a stub:

* ``ccmpath.cpp`` — 16 live lines, four functions, and **no header of its own**:
  ``Init_MPATH`` is declared in ``FUNCTION.H`` and the rest are nowhere. A stub
  would have to supply the declarations the shipped tree does not.
* ``udpaddr.cpp`` — 4 live lines, one function returning false, declared nowhere.
* ``nulldlg.cpp`` — 1 live line, returns ``GAME_NORMAL``, and neither the function
  nor ``GameType`` is declared in the tree.
* ``debug.cpp`` — 2 live lines, both ``typedef``s of ``__builtin_va_list``.

## Case study: Choose_Side, the Tiberian Dawn twin — and the survey that found it

The last turn surveyed the Red Alert ``function.h`` files and stopped. There are
118 Tiberian Dawn ones, and the reviewer was right that a survey of one side is
not a survey.

So the same measurement ran across all of them -- preprocess each file under the
game's own flags and list the classes its surviving code references -- and it
found five units referencing **no class of their own**:

| Unit | Live lines | Classes referenced |
|---|---|---|
| ``debug.cpp`` | 2 | *(none — a `typedef`)* |
| ``ipx.cpp`` | 4 | *(none)* |
| ``intro.cpp`` | 6 | *(none)* |
| ``stats.cpp`` | 30 | *(none)* |
| ``ipx95.cpp`` | 33 | *(none)* |
| ``rand.cpp`` | 34 | *(none)* |

``intro.cpp`` migrated. Its closure is four symbols and its body is two
assignments::

    void Choose_Side(void)
    {
     Whom = HOUSE_GOOD;
     ScenPlayer = SCEN_PLAYER_GDI;
    }

``HousesType`` and ``ScenarioPlayerType`` are ``DEFINES.H``'s, verbatim, and
``Whom`` and ``ScenPlayer`` are ``EXTERNS.H``'s -- the third and fourth units of
the whole bucket, and the first Tiberian Dawn one.

**The unit's real interest is that it is a twin, and the twins disagree.**
``cnc_intro`` migrated the Red Alert copy last turn: one assignment, and
``HOUSE_GOOD == 8``. The Tiberian Dawn copy assigns *two* globals and its
``HOUSE_GOOD == 0`` -- because ``HOUSE_NONE`` is the only negative value and
``HOUSE_GOOD`` immediately follows it, where the Red Alert enum has eight
enumerators between them. In *this* enum, 8 is ``HOUSE_MULTI5``; a multi-player
house. A translation that carried the Red Alert constant would assign that, and
nothing else in the diff would notice -- which is why the patch refuses any value
but 0 and why the harness checks both sides' constants before comparing
behaviour.

The two units share a name and nothing else, so they are separate crates. That
is the first time this repository has had two live copies of one module name, and
it is worth recording that the naming is by *unit*, not by name: ``cnc_intro``
carries the Red Alert copy the way ``cnc_packet`` carries the Tiberian Dawn one
and says so in its docs.

Two of the other five measured units, and why each needs more than a stub:

* ``rand.cpp`` — 34 live lines of real logic (a 256-entry deterministic table
  walk, plus ``Sim_IRandom``), and the closure it needs is ``Fixed_To_Cardinal``.
  That is declared with an ``#pragma aux`` **MASM** block in ``JSHELL.H``, and the
  only C++ body in the tree (``COORD.CPP:346``) is itself inline asm and sits
  behind ``#ifdef OBSOLETE`` with the note "this routine is replaced by assembly
  in COORDA.ASM". So it is the ``calcx``/``calcy`` wall again — but this time the
  file also carries a pure table walk, ``Sim_Random``, that needs nothing. The
  split is recorded rather than half-migrated, because the unit is not complete
  without ``Sim_IRandom``.
* ``stats.cpp``, ``ipx95.cpp`` — 30 and 33 live lines referencing no class, and
  reaching for ``<windows.h>``/Winsock, which is the Windows blocker the survey
  already records.

## Case study: IPX95, the unit whose closure is two words

The Tiberian Dawn survey of the last turn listed five ``function.h``-blocked units
referencing no class of their own. ``intro.cpp`` migrated. ``stats.cpp`` turned out
to rest on ``TimerClass``, which is the same ``FTIMER.H`` wall ``door`` hit. And
``ipx95.cpp`` -- 33 live lines -- turned out to need *two words*:

| Name | What it is |
|---|---|
| ``BOOL`` | a typedef, ``windows.h``'s |
| ``__stdcall`` | a macro, the Win32 calling convention |

Neither is behaviour. So the closure is two spellings and the module is fifteen
constant-returning functions -- **the first unit in this migration whose closure
carries no behaviour at all.**

And it is a *complete* unit, not a slice. The shipped source defines exactly the
five ``IPX_*`` wrappers plus the ten ``extern "C"`` stubs that stand in for the
Win95 IPX API, and all fifteen survive the preprocessor. The file's own comment
says what it is::

    // Stub in old IPX here ST - 12/20/2018 1:53PM

the path the game takes when the IPX protocol is unavailable on Windows 95,
compiled in. That is the whole of the module, and it is worth migrating precisely
because it is *not* nothing: the game branches on these answers.

**What makes this unit interesting is that its whole behaviour is its constants,
and they disagree with each other.** ``IPX_Open_Socket`` returns ``-1``,
``IPX_Close_Socket`` returns ``0``, and ``IPX_Get_Connection_Number`` returns
``-1`` again. Opening something that does not exist fails; closing something that
was never opened succeeds; there is no connection to number. A translation that
returned one value for all three would make the game believe a different thing
about the network at each call -- which is a behaviour change, not a cosmetic one.

The tests pin the constants individually rather than as a group for the same
reason, and the harness walks every socket number through both halves (a thousand
of them) rather than one, because "the stub ignores its argument" is the only
other claim these functions make.

Two smaller things the pre-pass had to do, both of which have bitten before:

* ``ipx95.h`` spells ``BOOL`` before its ``extern "C"`` block and **has no include
  guard at all** -- so the stub include goes in front of the block rather than
  after a ``#ifndef``. The route is the same one ``facing.h`` and ``intro.h`` take.
* ``ipx.h`` does not declare ``IPX_Broadcast_Packet`` at all; ``ipx95.cpp``
  defines it with no declaration in the closure. The harness declares it locally,
  which is what a caller of the shipped tree has to do too.

## Case study: Desired_Facing, the umbrella that contributed nothing — and the ABI bug the grid caught

``REDALERT/FACE.CPP`` includes ``function.h``, the umbrella that pulls in the whole
object model — and this time the umbrella **contributes nothing the unit uses.**
Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the shipped file, the unit
is 67 live lines whose only external names are ``DirType`` and the four arithmetic
operators, and both are declared in ``FACE.H``, the module's own header. The live
code compiles against ``FACE.H`` alone. So the pre-pass drops the umbrella and adds
the header the shipped file already had — **there is no stub, because there is
nothing to stub.** This is the eighth ``function.h`` unit to migrate and the first
with no closure work at all.

The unit itself is real geometry, which is what makes it worth having:

* ``Desired_Facing8`` takes the absolute differences, finds the larger axis, and
  returns the diagonal when the smaller is at least ``(bigger+1)/2`` of it — which
  rounds a diagonal to the nearest compass point. Measured thresholds: for bigger
  10, 20 and 50 they are 5, 10 and 25.
* ``Desired_Facing256`` divides the quadrant into thirty-seconds
  (``frac = smaller * 32 / bigger``) and mirrors them about the diagonal, so the
  eight octants each cover the same range — and answers ``0xFF`` when the two
  points coincide, which is the only input with no facing.

Three of my own expectations were wrong, and the shipped function corrected them.
Each is worth recording because each looks like a translation bug:

* The y axis points **down**: the shipped function computes ``ydiff = y1 - y2``,
  so a target with a larger y is south.
* A coincident pair answers **north-east**, not north: the ratio test
  ``(0+1)/2 <= 0`` holds trivially when both differences are zero, so the diagonal
  branch runs and adds ``0x0020`` to an otherwise-zero index — and it *returns*
  from there, which is the detail that makes the answer 32 rather than 96.
* The 256 facings put north at 0, east at 63, south at 127 and west at 192: each
  octant is 64 wide and the axis facings are the *last* of their octant, not the
  first.

**And the harness caught a real bug the Rust tests could not.** A facing is an
``unsigned char``, and the accumulated ``index`` can reach 256 before the final
``DirType(index)`` cast — so the answer wraps to 0. The Rust translation truncates
correctly and its own test pins that. But the C ABI was spelled
``extern "C" fn -> u8``, and an ``extern "C"`` function returning `u8` places it in
`AL` and leaves the upper bits of `EAX` **unguaranteed** — so the differential
harness, reading it as `int`, saw 256. The 2401-pair grid sweep found it, because
the cases where `index` reaches 256 are rare and the axis tests never hit one.
The ABI now widens to `i32` explicitly.

That is the second time this repository's harness has caught something its own
unit tests could not — the first was the stdio buffering in `cnc_fuse`'s round
trip -- and both were found by comparing against a grid rather than a case list.

## Case study: `DoorClass`, and the two walls that were solvable

``REDALERT/DOOR.CPP`` is a door's state machine -- closed, opening, open, closing
-- driven by a ``StageClass`` that counts frames, whose clock is the game's frame
counter. Both walls it hit were recorded as *measured* blockers rather than
guessed at. **Both turned out to be solvable, and neither needed the object
model.**

**The first was a genuine C++ defect in a vendor header.** ``FTIMER.H``'s
``TTimerClass<T>`` and ``CDTimerClass<T>`` both derive from ``BasicTimerClass<T>``
and reach its ``Started`` and ``Timer`` members unqualified. A dependent base's
members must be reached through ``this->``, and no conforming compiler accepts
the shipped spelling::

    ftimer.h:317:6: error: use of undeclared identifier 'Started'
      317 |         if (Started != 0xFFFFFFFFU) {

19 errors over 16 lines, every one the same shape. The repair is mechanical and
behaviour-preserving -- ``this->Started`` names the member the code already
meant -- and **measured: 19 errors to 0.** The subtle part is that only the 16
*sites* may be touched: the member declarations and the constructor's
member-init list contain the same words and must not be rewritten, and an
over-applied regex rewrote ``T Timer;`` into ``T this->Timer;`` and broke the
header in a new way. The repo's copy of ``FTIMER.H`` was restored
byte-identically from the pristine Steam source; the repair lives in the
extraction, where the diff is reviewable.

**The second was one missing word.** ``StageClass``'s timer is
``CDTimerClass<BasicTimerClass<FrameTimerClass>>``, and ``FrameTimerClass`` is two
one-liners over an ``extern long Frame``. Both are declared in ``JSHELL.H``, which
reaches ``<conio.h>`` -- **the DOS console header** -- for the ``getch``/``kbhit``
its keyboard class uses. ``door.cpp`` uses neither. So ``doorstub.h`` supplies the
two spellings, the way ``facingstub.h`` supplies ``ABS`` -- and unlike
``xstub.h``/``bfiostub.h``/``fusestub.h``, it carries **no behaviour at all**: a
frame counter and a readable view of it.

And then two translator limitations, both worked around in the post-pass rather
than papered over:

* **The base's fields are not flattened into the derived.** cpp2rust emits
  ``CDTimerClass<T>``'s struct with only its own two fields, but the method
  bodies it *did* translate reach ``(*this).Started`` -- a base member -- so the
  translation did not compile at all. The post-pass hoists the base's two fields
  to the derived's offset zero, which is exactly ``CDTimerClass<T>``'s layout.
* **Every function whose member-init list names a base is skipped.** That is the
  constructors, ``Stop``, ``Start`` and ``Is_Active`` -- six call sites left
  dangling. They are transcribed from the shipped header, where they live.
* **The normaliser drops the shipped default constructor** with the rest of
  ``DefaultConstructibleUnsafe``. That matters more than it sounds: the shipped
  ``DoorClass(NoInitClass const &)`` member-init list names only ``Control``, so
  it leaves ``State``, ``Stages`` and ``IsToRedraw`` **uninitialised**. A door
  whose state is uninitialised neither opens nor answers a stage. The post-pass
  restores ``DoorClass::DoorClass(void)`` from the shipped source and the wrapper
  constructs through it.

The measured behaviour, all of it pinned rather than assumed, and all of it
*not* what a first reading suggests:

* **The animation frame is not the stage.** Opening, ``Door_Stage()`` is the stage
  count; closing it is ``Stages - 1 - stage``, so the same stages run backwards.
* **``Stages`` is ``stages - 1``** -- one fewer frame than the caller asked for,
  because ``AI()`` stops the door when the stage reaches it. Measured, rate 1 and
  5 stages shows ``1, 2, 3, 3`` and lands open.
* **A door asked for one stage lands open immediately and shows frame -1.**
  ``Stages`` is 0, ``AI()``'s ``0 >= 0`` fires on the very first frame, and
  ``Door_Stage()`` for ``IS_OPEN`` is ``Stages - 1`` = -1. That is a shipped quirk
  of the arithmetic, pinned by the harness.
* **``Close_Door()`` re-arms the countdown timer**, so the descent starts one
  frame in and the open and close curves are *not* mirror images: measured
  ``1, 2, 2`` up and ``1, 0, 0`` down.
* **The frame counter is process-wide**, exactly as ``CONQUER.CPP``'s is, so the
  tests seed it. Several of my own expectations were wrong *because* they
  inherited the previous test's clock.

## Case study: the coordinate system, and the MSVC `__asm` that was not

``REDALERT/COORD.CPP`` was recorded as **blocked**, and the recorded reason was
"MSVC ``__asm`` in ``calcx``/``calcy``, live in ``COORD.CPP``". That verdict was
right about the wall and **wrong about its cause.**

The wall is two functions spelled in inline assembly::

    int __cdecl calcx(signed short param1, short distance)
    {
        __asm {
            movzx   eax, [param1]        ; EAX = zero-extend(param1)
            mov     bx,  [distance]
            imul    bx                   ; DX:AX = AX * BX, 16-bit signed
            shl     ax, 1                ; CF = old bit 15
            rcl     dx, 1                ; 16-bit rotate through carry
            mov     al, ah
            mov     ah, dl
            cwd                         ; DX = sign-extend(AX) -- AX UNCHANGED
        }
    }

and ``calcy``, the same plus a trailing ``neg eax``. **Every one of those is a
16-bit integer operation with a 16-bit truncation**, so the whole thing is a pure
integer expression. The pre-pass re-spells it statement for statement, with the
shipped instructions kept above each so the diff is auditable, and the harness
proves it: the same instruction sequence run through GNU inline assembly, against
the re-spelling, over **67,708,864 parameter pairs with 0 mismatches.**

**The detail that made this look un-portable rather than merely ugly** is ``cwd``.
``cwd`` writes **DX only** -- AX is unchanged -- and EAX's upper half is the zero
``movzx`` put there, and no 32-bit instruction touches it. So what the caller
receives is the **zero extended** 16-bit answer, not a sign-extended one. Read it
as sign-extended, as a first reading does, and every negative case is wrong in the
same direction: ``calcx(-32768, -128)`` answers **+32768**, not -32768.

The second half of the closure is the object model, and it turns out this unit
needs none of it. Measured: after the preprocessor, the names the live functions
use are the composite unions (``COORD_COMPOSITE``, ``CELL_COMPOSITE``,
``LEPTON_COMPOSITE``), the inline accessors that read them, ``Rect``,
``TargetClass``, the facing, and ``Pixel_To_Lepton``. Everything the umbrella
carries -- ``ObjectClass``, ``HouseClass``, ``TechnoClass``, the straws and the
pipes -- is reached only from *comments*. So ``function.h`` is routed at
``coordstub.h``, the way ``doorstub.h`` and ``facingstub.h`` are.

**And the harness caught three translator limitations, each fixed in the
post-pass rather than hidden:**

1. **The packed widths.** The shipped ``COORDINATE`` is an ``unsigned long`` --
   four bytes on the game's DOS and Windows targets -- and ``CELL`` is a ``signed
   short``. cpp2rust spells them ``u64``, which makes the unions 8 bytes and puts
   every field read in the wrong place. Measured by the coordinate grid:
   ``XY_Coord`` answered 0 where the shipped one answered the packed value.
2. **The 7-bit bitfields.** The shipped ``CELL_COMPOSITE::Sub`` is
   ``unsigned X : 7; unsigned Y : 7;``, which packs X into bits 0..6 and Y into
   bits 7..13. A Rust struct cannot declare a bitfield, so the pair is packed by
   hand and the reads go through accessors -- which is measured:
   ``XY_Cell(0, 1)`` answers **128**, not 256.
3. **The byte-view reads.** The unit reads a coordinate's ``Sub`` fields through
   a parameter the translator flattened to a ``u64``, so the translation read a
   field of an integer. The post-pass re-binds the union the shipped parameter
   already was.

## Case study: `FlyClass`, and the assembler wall that was a misdiagnosis

``REDALERT/FLY.CPP`` is ``FlyClass``: the vector physics a flying object does
every frame. It was recorded as **blocked**, and the recorded reason was right
about the wall and **wrong about its cause.** The row said::

    its closure is `Coord_Move` -> `Move_Point` -> `calcx`/`calcy`, and those two
    are raw MSVC `__asm`. clang rejects the syntax ... There is no route through
    it that does not reach the assembler.

All of that is true of the shipped file. None of it is true of the wall. ``calcx``
and ``calcy`` are the shipped instruction sequence::

    movzx eax, [param1]   mov bx, [distance]   imul bx
    shl ax, 1             rcl dx, 1            mov al, ah
    mov ah, dl            cwd                  [neg eax]

and **every one of those is a 16-bit integer operation with a 16-bit truncation**
-- so the whole thing is a pure integer expression. ``COORD.CPP`` migrates them
(`cnc_coord`) and its harness proves the re-spelling against the real
instructions over **67,708,864 parameter pairs**. ``FlyClass``'s post-pass routes
its ``Coord_Move`` call onto ``cnc_coord``, so the body exists exactly once.

What remains for the unit itself is a closure of its own, and it is small:
``MPHType`` and its zero, ``PIXEL_LEPTON_W``, two members of the 245-line
``fixed`` class, ``div`` from the standard library, and the coordinate type with
its high-bit mask. The umbrella ``function.h`` reaches none of those -- measured,
the names the two live functions use are exactly that list -- so it is routed at
``flystub.h``, the way ``doorstub.h`` and ``facingstub.h`` are.

**Two translator limitations, both fixed in the post-pass:**

* **``div`` had no body.** The translator emitted the call and not the
  definition, because the declaration is the standard library's. Spelled here
  from the shipped semantics -- the quotient, and a remainder carrying the
  numerator's sign, which is what C's ``div`` is defined to do.
* **The coordinate was eight bytes wide.** The shipped ``COORDINATE`` is an
  ``unsigned long`` -- four bytes on the game's DOS and Windows targets -- and
  cpp2rust spelled it ``u64``, which would have put the coordinate a word out of
  step with the module that owns it. Narrowed to the same width ``cnc_coord``
  asserts.

**The measured behaviour, none of it what a first reading gives.** A ceiling of
18 at half throttle moves 18 leptons a frame, which is one pixel and 8 over -- so
the fraction carries, and the coordinate advances by a whole pixel only once
``PIXEL_LEPTON_W`` leptons have accumulated. Measured frame by frame, the X lepton
component and the accumulator are ``109/8, 128/6, 147/4, 166/2, 185/0,
194/8`` -- and **frame 5 wraps the carry back past the pixel**, which is the case
that catches an accumulator that is assigned rather than advanced. The throttle
rounds: ``fixed(speed, 256)`` at the shipped 16-bit fraction, converted back with
the shipped rounding, so 128 over 256 -- exactly one half -- rounds **up** and
gives the whole ceiling, while 127 gives nothing at all. And the edge *puts the
coordinate back*: ``Physics`` refuses a move that sets ``HIGH_COORD_MASK`` and
answers ``IMPACT_EDGE`` with the coordinate unchanged, which is how the caller
learns about the edge -- by finding the object unmoved.

## Next modules


Nothing on the list is left. The bucket the survey calls "hybrid-ready" is
drained: the codec/asset layer (`cnc_mixfile`, the last of it, and the module
every other one reads its assets through) is migrated and differentially
verified, and every module that is differential-testable without either the
heap-allocation closure (`function.h`) or an operating system this project does
not target is done.

What is next is therefore not a translation but a decision:
## Band 3 — the object-model wall (measured, not queued)

These five units were **not in the migration queue** when measured. Their measurements establish the boundary the hybrid route cannot cross; `turret` and the `FootClass`/`DriveClass` closure below have since been migrated. The plan intends two non-migration routes for these units:

1. **Reimplement under the object model** — push the OO layer into the C++ core and draw a C ABI around the remainder (the "stub/de-virtualise" route, three times proven on `cnc_flasher`, `cnc_facing`, `cnc_fuse`). This is the route for units whose closure reaches `function.h` but whose own logic could be wrapped behind a C ABI.

2. **Declared impossible — VMT-dependent** — units that read and write C++ virtual-method tables by hand. These are impossible to translate faithfully with current tools and the plan says so with the measurement rather than quietly leaving them out.

| Unit | Measured count | Why it is band 3 |
|---|---|---|
| `turret` (Tiberian Dawn) | 10 live statements; 3,541-line umbrella-stripped closure (3,549 under shipped defines); one base constructor (`DriveClass(classid, house)`); two undefined `virtual`s; `FOOT.H` 38 `virtual` declarations | **CLOSED — migrated**: `cnc_turret_td` (Tiberian Dawn) and `cnc_turret` (Red Alert), each with a crate, a harness and a regen script; the `DriveClass` closure it delegated to is migrated as `cnc_drive`/`cnc_drive_td` and `FootClass` as `cnc_foot`/`cnc_foot_td`. Route taken: reimplement under object model. |
| `stats` (Red Alert) | 30 own live lines (shipped defines); reaches `Winsock`/`CPUType`; `FTIMER.H` defect same as `door` (19→0) | On the wrong side of the `WIN32` question — live only under shipped defines; reaches Windows APIs the tree does not have. Route: reimplement under object model. |
| `tracker` (Red Alert) | 55 live lines walking global collections `Houses`, `Teams`, `TeamTypes`, `Units`, `Vessels`, `Aircraft`, `Buildings`, `Bullets`, `Infantry`, `Animations` (provisional) | Every line walks the object model — the 277-file `function.h` blocker itself. Route: reimplement under object model. |
| `ABSTRACT.CPP` (Red Alert) | 27 live lines (30 own + 5 with umbrella); hand-manipulates vtable pointer in `Delete_This` | Direct vtable manipulation — impossible to translate faithfully. Route: declared impossible / VMT-dependent. |
| `FootClass` / `TechnoClass` core | The base hierarchy behind `turret`, `stats`, `tracker`, and 200+ other units | Concrete bases with data and inline virtuals; the whole `function.h` umbrella. **Closed in part**: `FootClass` and `DriveClass` are migrated as `cnc_foot`/`cnc_drive` and their Tiberian Dawn twins. Route for the remainder: declared impossible / VMT-dependent. |

So the boundary is explicit for what remains: `turret`, `FootClass`, `DriveClass` and `house` have been migrated (see the disposition table), while `stats` and `tracker` could in principle be reimplemented by pushing their OO layer into the C++ core and drawing a C ABI around the remainder — the route `cnc_flasher`, `cnc_facing`, `cnc_fuse` proved three times. `ABSTRACT.CPP` manipulates virtual-method tables by hand and is declared impossible to translate faithfully; no amount of stubbing can recover the vtable layout the original code depends on.

1. **The `function.h` layer.** 177 Red Alert and 145 Tiberian Dawn files include
   the umbrella that pulls in the whole object model (the 168 was a stale tally —
   superseded by `tools/gen_todo.py`'s `assert verdict blocked: includes
   function.h: 322 (REDALERT 177 + TIBERIANDAWN 145)`). Each of those needs its
   OO layer pushed into the C++ core and a C ABI drawn around the remainder --
   a port of the core, not a translation.
2. **The 44 compiled-out units** (`#if (0)` from top to bottom, `PACKET.CPP`
   among them): there is nothing in them to translate, only a preamble.
   (The 26 was a stale tally — superseded by `tools/gen_todo.py`'s `assert
   verdict compiled out (#if (0)): 44 (REDALERT 37 + TIBERIANDAWN 7)`; the
   classifier asks the preprocessor, and a guard-level scan of the 44: 22 behind
   a literal `#if (0)`, 18 behind a build symbol this build never defines —
   `WOLAPI_INTEGRATION`, `WIN32`, `__BORLANDC__` — and 4 behind no guard at all:
   `class`, `crew` in both games, `inibin`.)

### What is left of the "hybrid-ready" bucket, and why

The survey still classifies 44 Red Alert / Tiberian Dawn units (42 unique stems) as needing only
a header closure (the 48 was a stale tally — superseded by `tools/gen_todo.py`'s
`assert ready-units (per-row ok-needs-header-closure): 42`). Accounted for, one
line each — a module is either already
migrated, already translated inside a bigger closure, or blocked by something a
translation cannot remove:

| Module | Disposition |
|---|---|
| `base64`, `buff`, `blowfish` (incl. `blwstraw`, `blowpipe`), `b64straw`, `b64pipe`, `crc` (incl. `crcstraw`, `crcpipe`), `dtable`, `field`, `fixed`, `ini`, `itable`, `lcw`, `lcwuncmp`, `lcwstraw`, `lcwpipe`, `lzo1x`, `lzostraw`, `lzopipe`, `lzwstraw`, `lzwpipe`, `mixfile`, `mp`, `palette`, `pipe`, `pk`/`pkpipe`/`pkstraw` (the `cnc_pkstraw` closure, which carries the `mp` engine as well), `random`, `rect`, `rgb`/`hsv`, `rndstraw`, `sha` (incl. `shastraw`, `shapipe`), `shape`, `straw`, `cstraw` | migrated, each with a crate, a harness and a regen script |
| `lzw.cpp` | translated **inside** `cnc_lzwpipe`/`cnc_lzwstraw`: their closures compile it, so the engine they drive is already verified (18 checks each). A standalone `cnc_lzw` would be a second copy of code that already exists. |
| `packet.cpp` (Tiberian Dawn) | migrated as `cnc_packet`: the class has no inheritance and no virtuals, and its closure is the `field` one plus the shipped list surgery. |
| `packet.cpp` (Red Alert) | the whole body is inside `#if (0)`, so there is nothing to translate. |
| `xstraw.cpp` / `xpipe.cpp` | migrated as `cnc_xstraw`, which carries both the straws and the pipes: one crate per *family*, the way `cnc_lzwstraw` and `cnc_lzwpipe` are two crates over one shared closure. The `Buffer` halves were already inside every straw/pipe closure; the `File` halves are what the `xstub.h` pre-pass reopened. The pipes also stand alone as `cnc_xpipe`, with a crate, a harness and a regen script. |
| `fuse.cpp` | migrated as `cnc_fuse`. Nine of the ten closure names come from headers that are in the tree; the tenth, `FileClass`, is the non-virtual POSIX spelling `xstub.h` uses. `Distance` is carved out of `COORD.CPP`, whose assembler half is left alone. |
| `face.cpp` | migrated as `cnc_face`. The umbrella contributed **nothing** the unit uses — the 67 live lines reach only what `FACE.H` declares — so the pre-pass drops it and adds the module's own header. No stub, because there is nothing to stub. Its harness caught an ABI defect (`extern "C" fn -> u8` leaving the upper return bits unguaranteed) that the Rust tests could not. |
| `ccten.cpp` | **not reachable, and measured**: 35 live lines, 8 functions, all trivial — but the file declares none of them, and `Init_TEN`/`Connect_TEN`/`Destroy_TEN_Connection` are declared nowhere in the tree. A stub would have to supply the declarations. |
| `faceprobe.cpp` | not a unit: my own probe, removed from the extraction. |
| `ipx95.cpp` | migrated as `cnc_ipx95`. Its closure is **two words** — `BOOL` (a typedef) and `__stdcall` (a macro) — and neither is behaviour, so it is the first unit whose closure carries none. Fifteen constant-returning functions, all of them complete: the file's own comment is "Stub in old IPX here ST - 12/20/2018", the path taken when IPX is unavailable. `ipx.h` does not declare `IPX_Broadcast_Packet`, so the harness declares it locally. |
| `stats.cpp` | **measured, and the wall is narrower than it looked**: the `FTIMER.H` defect is the same one `door` solved (19 errors to 0 by qualifying the 16 sites), and `CDTimerClass`'s six bodies were never missing -- they live inline in `ftimer.h`, and the translator was only skipping the member-init lists that name a base. What remains is `TimerClass` itself and `stats`'s own `statsbar`/`StatsBar` closure, which reaches `RAWSTEP.CPP`'s `Stuff` shapes and `TIMER.CPP`'s `CDTimerClass` bodies through the object model -- not attempted yet. |
| `intro.cpp` (Tiberian Dawn) | migrated as `cnc_intro_td`. Four symbols, two assignments, and **not** the Red Alert twin: `HOUSE_GOOD` is 0 here, not 8, because `HOUSE_NONE` is the only negative value and `HOUSE_GOOD` immediately follows it. In *this* enum 8 is `HOUSE_MULTI5`, so a constant carried over would assign a multi-player house. |
| `rand.cpp` | migrated as `cnc_rand` (Red Alert) and `cnc_rand_td` (Tiberian Dawn), each with a crate, a harness and a regen script. `Fixed_To_Cardinal` is re-spelled as the pure 32-bit integer expression its six MASM instructions compute. |
| `stats.cpp` / `ipx95.cpp` | 30 and 33 live lines referencing no class, reaching `<windows.h>`/Winsock — the Windows blocker. |
| `intro.cpp` (Red Alert) | migrated as `cnc_intro`. Two symbols (`HousesType` from `DEFINES.H`, `Whom` from `EXTERNS.H`) and one assignment; `HOUSE_GOOD` is 8, measured by walking the enum, and the whole module rests on it. |
| `ccmpath.cpp` | **not reachable, and measured**: 16 live lines and *no header of its own* — `Init_MPATH` is declared in `FUNCTION.H:783` and the other three functions are declared nowhere in the tree. A stub would have to supply declarations the shipped tree does not. |
| `udpaddr.cpp` | **not reachable, and measured**: 4 live lines, one function returning false, declared nowhere. |
| `nulldlg.cpp` | **not reachable, and measured**: 1 live line, returns `GAME_NORMAL`, and neither the function nor `GameType` is declared in the tree. |
| `debug.cpp` (Red Alert) | **compiled out**: 0 own live lines under the shipped defines — the whole body sits under `#ifdef CHEAT_KEYS`, which `DEFINES.H` enables only for `INTERNAL_VERSION`/`PLAYTEST_VERSION`, neither shipped; the Tiberian Dawn twin is live as `cnc_debug_td`. |
| `fly.cpp` | **measured, and the wall is gone**: its closure was `Coord_Move` -> `Move_Point` -> `calcx`/`calcy`, recorded as "raw MSVC `__asm`, no route that does not reach the assembler". That was wrong about the cause -- the two functions are a **pure integer expression**, re-spelled and verified against the real instructions over 67,708,864 pairs. `COORD.CPP` itself is migrated as `cnc_coord`, so the wall is closed and what remains is `fly`'s own `FlyClass` plus `DriveClass`. |
| `door.cpp` | migrated as `cnc_door`. Its wall was **solvable in two parts**: `FTIMER.H` carries a genuine C++ defect -- `TTimerClass<T>` and `CDTimerClass<T>` reach their dependent base's `Started`/`Timer` unqualified, which no conforming compiler accepts, 19 errors -- repaired by qualifying exactly the 16 sites the compiler names (measured, 19 to 0); and `JSHELL.H` reaches `<conio.h>`, the DOS console header, for `getch`/`kbhit` the module never uses, which `doorstub.h` supplies instead. And there *was* a `FTIMER.CPP`: the six bodies live inline in `ftimer.h`, so they were never missing -- only the translator was skipping every member-init list that names a base, which the post-pass restores. |
| `tracker.cpp` | **blocked by the object model itself**: 55 live lines, and every one of them walks the global collections `Houses`, `Teams`, `TeamTypes`, `Units`, `Vessels`, `Aircraft`, `Buildings`, `Bullets`, `Infantry`, `Animations` -- the whole object model, which is what the 277-file blocker is (the 286 was a stale tally — superseded by `tools/gen_todo.py`'s `assert verdict blocked: includes function.h: 277`). |
| `turret.cpp` | migrated as `cnc_turret` (Red Alert) and `cnc_turret_td` (Tiberian Dawn), each with a crate, a harness and a regen script. The `DriveClass` closure its constructor delegates to is migrated as `cnc_drive`/`cnc_drive_td` (below). |
| `facing.cpp` | migrated as `cnc_facing`. Its umbrella was supplying four of the five names it needed from headers that *are* in the tree, and one — `ABS` — from the missing vendor `<wwlib32.h>`, which is spelled as the macro its use site has to mean and disclosed as a deviation. See the case study. |
| `int.cpp` | one translation unit of four statics (`bignum::Error` and the rest); they are inside the `pk`, `ini` and `mixfile` closures, which is why those slices carry them. |
| `stub.cpp`, `_wsproto.cpp` | no code: a `main()` and one global. |
| `ramfile.cpp` | migrated as `cnc_ramfile`. Its `FileClass` base is a *pure* ABC with **no data members** — and the feasibility note's prediction for that case was wrong: see the case study below. |
| `bfiofile.cpp` | migrated as `cnc_bfiofile`. Its own logic is written against the *base's* primitives — seven qualified `RawFileClass::` calls reaching the disk — so the base had to be in the closure. See the `cnc_bfiofile` case study below. |
| `iconlist.cpp` | **compiled out**: the whole body, line 16 to 907, is inside `#ifdef WOLAPI_INTEGRATION`, which is defined nowhere in the tree — not a header, not a makefile, not a project file. Preprocesses to zero lines. |
| `lzwotraw.cpp` | migrated as `cnc_lzwotraw`, with a crate, a harness and a regen script. Its shipped defects (the `stageing_buffer`/`staging_buffer` mismatch and the other misspellings) are corrected in the extraction and asserted absent by the pre-pass. |
| `sprite.cpp` | `#include <wwlib32.h>` — a vendor library that is not in the tree (nor anywhere on disk). |
| `carry.cpp` | 64 live lines, and `BuildingTypeClass`, `CarryoverClass`, `InfantryTypeClass`, `UnitTypeClass` and `VesselTypeClass` in tow — the object model, i.e. the 277-file blocker (the 286 was a stale tally — superseded by `tools/gen_todo.py`'s `assert verdict blocked: includes function.h: 277`). |
| `key.cpp` / `keyboard.cpp` | `key.h` includes `<windows.h>` *and* `..\wwflat32\include\keyboard.h`; the keyboard buffer is filled from the Windows message loop. |
| `w95trace.cpp` | migrated as `cnc_w95trace`, with a crate, a harness and a regen script. |
| `cominit.cpp` | migrated as `cnc_cominit`, with a crate, a harness and a regen script. Its nine live lines call `OleInitialize`/`OleUninitialize` through the win32shim stub spellings. |
| `dde.cpp` / `ccdde.cpp` (Red Alert) | **live under shipped defines; unqueued this plan**: `#ifdef WIN32` from line 44/52 to the end, and the shipped `RedAlert.vcxproj:71` defines `WIN32` on the command line — so under the shipped flags `dde.cpp` measures 83 and `ccdde.cpp` 130 own live lines (both 0 under `-DTRUE_FALSE_DEFINED` alone; GAP-10 verdict below). The earlier "compiled out" reading was a premise about where `WIN32` comes from, corrected below. |
| `internet.cpp` / `tcpip.cpp` (Red Alert) | **live under shipped defines; unqueued this plan**: `#ifdef WIN32` from line 50/56; 198 and 382 own live lines under the shipped flags (both 0 under `-DTRUE_FALSE_DEFINED` alone) — GAP-10 measurements. |
| `rawolapi.cpp`, `wolapiob.cpp`, `woledit.cpp` | **compiled out**: the same `#ifdef WOLAPI_INTEGRATION`, from the first conditional to the last, with no `#else` to fall back on. Each preprocesses to zero lines — 1,911, 3,065 and 137 lines of source, none of it live. |
| `mplib.cpp` | migrated as `cnc_mplib`, with a crate, a harness and a regen script. |
| `mpmgrd.cpp` | DOS DPMI: `<i86.h>`, `magic.h`, `rtq.h`. |
| `getcpu.cpp` | migrated as `cnc_getcpu`, with a crate, a harness and a regen script. Its CPUID closure (`Detect_MMX_Availability`, `CPUType`, `VendorID`) is ported from the `CPUID.ASM` leaves. |
| `bmp8.cpp` | migrated as `cnc_bmp8`, the way `mixfile` was: the module's own logic is the read and the palette transform, and `bmp8stub.h` spells the GDI surface over stdio and a recorder — `ReadFile` records each request and its bytes, `CreatePalette` records the 256 entries it is handed, `CreateDIBitmap` records the info header. What is *not* here: `drawBmp`, which is GDI end to end, and the shipped `~BMP8`, which spells `hBitmap` where the class declares `hBMP` — so the file as shipped does not compile at all, and the pre-pass corrects it (see the case study below). |
| `dibfile.cpp` / `dibutil.cpp` | their bodies are inside `#if (0)` ("ST - 5/8/2019"), and what they *would* call is `dibapi.h`'s GDI layer. |
| `mpu.cpp` | `Get_CPU_Clock` is inline assembly (`db 0fh,031h`) under a `__BORLANDC__` guard that is never defined. |
| `bench.cpp`, `alloc.cpp` | compiled out (`#if (0)`) from top to bottom; `bench`'s only use of `mpu.h` dies with it. |
| `ccdde.cpp` (Tiberian Dawn) | migrated as `cnc_ccdde_td`, with a crate, a harness and a regen script. |
| `dde.cpp` (Tiberian Dawn) | migrated as `cnc_dde_td`, with a crate, a harness and a regen script. |
| `tcpip.cpp` (Tiberian Dawn) | migrated as `cnc_tcpip_td`, with a crate, a harness and a regen script. |
| `ipx.cpp` (Tiberian Dawn) | migrated as `cnc_ipx_td`, with a crate, a harness and a regen script. |
| `winstub.cpp` (Tiberian Dawn) | migrated as `cnc_winstub_td`, with a crate, a harness and a regen script. |
| `terrain.cpp` (Tiberian Dawn) | migrated as `cnc_terrain_td`, with a crate, a harness and a regen script. |
| `reinf.cpp` (Tiberian Dawn) | migrated as `cnc_reinf_td`, with a crate, a harness and a regen script. |
| `scenario.cpp` (Tiberian Dawn) | migrated as `cnc_scenario_td`, with a crate, a harness and a regen script. |
| `startup.cpp` (Tiberian Dawn) | migrated as `cnc_startup_td`, with a crate, a harness and a regen script. |
| `combuf.cpp` (Tiberian Dawn) | migrated as `cnc_combuf_td`, with a crate, a harness and a regen script. |
| `iomap.cpp` (Tiberian Dawn) | migrated as `cnc_iomap_td`, with a crate, a harness and a regen script. |
| `internet.cpp` (Tiberian Dawn) | migrated as `cnc_internet_td`, with a crate, a harness and a regen script. |
| `teamtype.cpp` (Red Alert) | migrated as `cnc_teamtype`, with a crate, a harness and a regen script. |
| `saveload.cpp` (Red Alert) | migrated as `cnc_saveload`, with a crate, a harness and a regen script. |
| `score.cpp` (Red Alert) | migrated as `cnc_score`, with a crate, a harness and a regen script. |
| `sidebarglyphx.cpp` (Tiberian Dawn) | migrated as `cnc_sidebarglyphx_td`, with a crate, a harness and a regen script. |
| `sidebar.cpp` (Tiberian Dawn) | migrated as `cnc_sidebar_td`, with a crate, a harness and a regen script. |
| `ioobj.cpp` (Tiberian Dawn) | migrated as `cnc_ioobj_td`, with a crate, a harness and a regen script. |
| `init.cpp` (Tiberian Dawn) | migrated as `cnc_init_td`, with a crate, a harness and a regen script. |
| `display.cpp` (Tiberian Dawn) | migrated as `cnc_display_td`, with a crate, a harness and a regen script. |
| `nulldlg.cpp` (Tiberian Dawn) | migrated as `cnc_nulldlg_td`, with a crate, a harness and a regen script. |
| `netdlg.cpp` (Tiberian Dawn) | migrated as `cnc_netdlg_td`, with a crate, a harness and a regen script. |
| `mplayer.cpp` (Tiberian Dawn) | migrated as `cnc_mplayer_td`, with a crate, a harness and a regen script. |
| `findpath.cpp` (Tiberian Dawn) | migrated as `cnc_findpath_td`, with a crate, a harness and a regen script. |
| `map.cpp` (Tiberian Dawn) | migrated as `cnc_map_td`, with a crate, a harness and a regen script. |
| `radar.cpp` (Tiberian Dawn) | migrated as `cnc_radar_td`, with a crate, a harness and a regen script. |
| `anim.cpp` (Tiberian Dawn) | migrated as `cnc_anim_td`, with a crate, a harness and a regen script. |
| `team.cpp` (Tiberian Dawn) | migrated as `cnc_team_td`, with a crate, a harness and a regen script. |
| `ipxmgr.cpp` (Tiberian Dawn) | migrated as `cnc_ipxmgr_td`, with a crate, a harness and a regen script. |
| `queue.cpp` (Red Alert) | migrated as `cnc_queue`, with a crate, a harness and a regen script. |
| `queue.cpp` (Tiberian Dawn) | migrated as `cnc_queue_td`, with a crate, a harness and a regen script. |
| `house.cpp` (Red Alert) | migrated as `cnc_house`, with a crate, a harness and a regen script. |
| `conquer.cpp` (Red Alert) | migrated as `cnc_conquer`, with a crate, a harness and a regen script. |
| `conquer.cpp` (Tiberian Dawn) | migrated as `cnc_conquer_td`, with a crate, a harness and a regen script. |
| `mapedsel.cpp` (Red Alert) | migrated as `cnc_mapedsel`, with a crate, a harness and a regen script. |
| `mpgset.cpp` | migrated as `cnc_mpgset`, with a crate, a harness and a regen script. |
| `mapedtm.cpp` (Red Alert) | migrated as `cnc_mapedtm`, with a crate, a harness and a regen script. |
| `tenmgr.cpp` | migrated as `cnc_tenmgr`, with a crate, a harness and a regen script. |
| `wspipx.cpp` | migrated as `cnc_wspipx`, with a crate, a harness and a regen script. |
| `tevent.cpp` | migrated as `cnc_tevent`, with a crate, a harness and a regen script. |
| `taction.cpp` | migrated as `cnc_taction`, with a crate, a harness and a regen script. |
| `vortex.cpp` | migrated as `cnc_vortex`, with a crate, a harness and a regen script. |
| `mcimovie.cpp` | migrated as `cnc_mcimovie`, with a crate, a harness and a regen script. |
| `mci.cpp` | migrated as `cnc_mci`, with a crate, a harness and a regen script. |
| `inicode.cpp` | migrated as `cnc_inicode`, with a crate, a harness and a regen script. |
| `bullet.cpp` (Tiberian Dawn) | migrated as `cnc_bullet_td`, with a crate, a harness and a regen script. |
| `foot.cpp` (Tiberian Dawn) | migrated as `cnc_foot_td`, with a crate, a harness and a regen script. |
| `session.cpp` (Red Alert) | migrated as `cnc_session`, with a crate, a harness and a regen script. |
| `mapedplc.cpp` (Red Alert) | migrated as `cnc_mapedplc`, with a crate, a harness and a regen script. |
| `mapedplc.cpp` (Tiberian Dawn) | migrated as `cnc_mapedplc_td`, with a crate, a harness and a regen script. |
| `mapedsel.cpp` (Tiberian Dawn) | migrated as `cnc_mapedsel_td`, with a crate, a harness and a regen script. |
| `mapedit.cpp` (Red Alert) | migrated as `cnc_mapedit`, with a crate, a harness and a regen script. |
| `mapedit.cpp` (Tiberian Dawn) | migrated as `cnc_mapedit_td`, with a crate, a harness and a regen script. |
| `mapedtm.cpp` (Tiberian Dawn) | migrated as `cnc_mapedtm_td`, with a crate, a harness and a regen script. |
| `mapeddlg.cpp` (Red Alert) | migrated as `cnc_mapeddlg`, with a crate, a harness and a regen script. |
| `mapeddlg.cpp` (Tiberian Dawn) | migrated as `cnc_mapeddlg_td`, with a crate, a harness and a regen script. |
| `drive.cpp` (Tiberian Dawn) | migrated as `cnc_drive_td`, with a crate, a harness and a regen script. |
| `drive.cpp` (Red Alert) | migrated as `cnc_drive`, with a crate, a harness and a regen script. |
| `foot.cpp` (Red Alert) | migrated as `cnc_foot`, with a crate, a harness and a regen script. |
| `cdfile.cpp` (Red Alert) | migrated as `cnc_cdfile`, with a crate, a harness and a regen script. |
| `rawfile.cpp` | migrated as `cnc_rawfile` (Red Alert) and `cnc_rawfile_td` (Tiberian Dawn), each with a crate, a harness and a regen script. |

**GAP-10 verdict (measured 2026-12-07; re-run with `python3 tools/measure_units.py --defines shipped REDALERT/STATS.CPP`):** the shipped build supports reading (b) — `WIN32` rides the command line (`RedAlert.vcxproj:71`), so of the five contested units `ccdde.cpp`/`dde.cpp`/`internet.cpp`/`tcpip.cpp`/`stats.cpp`, all read 0 own live lines under `-DTRUE_FALSE_DEFINED` alone but under the shipped defines measure 130/83/198/382/30 own live lines, and branch (b) was taken: `dde`, `ccdde`, `internet` and `tcpip` are recorded above as `live under shipped defines; unqueued this plan` (no migration rows; the next plan owns them), while `stats.cpp`'s existing live rows stand. Supporting facts, all grepped/measured: live `#define WIN32` exists at exactly `REDALERT/WIN32LIB/RAWFILE.H:42`, `REDALERT/WIN32LIB/TIMER.H:39`, `REDALERT/WIN32LIB/wwstd.h:46`, `REDALERT/WIN32LIB/MODEMREG.H:18`, `TIBERIANDAWN/REAL.H:124`, `TIBERIANDAWN/WIN32LIB/RAWFILE.H:42`, `TIBERIANDAWN/WIN32LIB/TIMER.H:39`, `TIBERIANDAWN/WIN32LIB/MODEMREG.H:18` (plus `WIN32_LEAN_AND_MEAN` spellings and two commented-out lines the grep also surfaces); no game unit's include chain reaches `REAL.H` — no source file `#include`s it anywhere in the tree, it is referenced only by `TiberianDawn.vcxproj:273`'s `ClInclude` list — and the four WIN32LIB sites are `#ifndef WIN32` fallbacks that cannot fire once the command line defines the symbol, so no header hands any of the five units `WIN32` under bare protocol flags (their `#ifdef WIN32` guards sit before every include and each unit's full expansion is 0 lines under flag set (a)). Evidence: `.omo/evidence/task-1-migrate-remaining-units.md`.

So the bucket is drained of everything a translation can reach, and the last of
it is `cnc_mixfile`. Everything above is either already in the workspace or
needs an operating system, a vendor library, or a fixed shipped-source bug
first.

Done since that list was written:

* `cnc_palette` (with the restored `RGBClass::Set`/`HSVClass::Set`);
* the full 55-entry `cnc_mp` surface (which found the `++(*p)`/`*(++p)`
  mistranslation);
* the whole lzo family (`cnc_lzo1xc`, `cnc_lzo1xd`, `cnc_lzostraw`,
  `cnc_lzopipe`) — the goto blocker solved with the state-machine pre-pass;
* the lzw family (`cnc_lzwpipe`, `cnc_lzwstraw`) — the E0038 blocker solved by
  trimming `xstraw`/`xpipe` to their `Buffer` variants (the `File` ones need
  `FileClass`, whose all-pure-virtual interface is what E0038 was), and the
  `LZWEngine` constructor (`Reset()`: every dict entry UNUSED, CodeValue = -1)
  restored after cpp2rust lowered the local as `zeroed()`, which made the two
  compressors diverge on the very first block;
* `cnc_pkstraw` and `cnc_pkpipe` — the nine-translation-unit closures with the
  long-precision engine inside them, which is where the Win32 `digit` width pin
  stopped being a footnote: without it the DER decode loses half the modulus and
  the key exchange cannot work at all. They also needed the base prefix aligned
  across every segment, and `patch_pipe_inherited` now rewrites the
  `(*this).Method(` spelling as well as `self.Method(` — the pipe half's
  `Key` method leaves the post-flush call in the former form and recursed
  forever.
* `cnc_cstraw` (`CacheStraw`) — the request-shaping straw, whose whole behaviour
  is invisible unless the harness counts how often the source was asked for
  data. It also needed `Buffer::Reset`'s `free` spelling out: cpp2rust lowers it
  through `malloc_usable_size`, which nothing provides, so the size has to be
  written from the buffer's own `Size` field.
* `cnc_shape` (the two shape globals and `Set_Shape_Buffer`) — a
  self-contained, differential-testable unit, and the module that shows the
  survey's limit: "parses" and "migratable" are different questions, and the
  rest of the "ready" bucket is blocked by something other than parsing.
* `cnc_buff` (`Buffer`) — the storage class the whole stream layer allocates
  through, which closed out the `Buffer`/`Straw`/`Pipe` layer. It is also the
  module that pinned the `new`/`delete` mismatch as a general hazard: the
  allocation and the free must be spelled the same way, or the process dies in
  the allocator.
* `cnc_mixfile` (`MixFileClass`, the MIX archive reader) — the deepest closure
  translated so far, and the one that settled the flatten-the-base work the
  feasibility note only described. See the case study below for what it needed:
  the archive header struct pinned to the 6 bytes the format is actually laid
  out with, the closure's five Win32 widths pinned, the module's static `List`
  linked in place, the digest's engine constructed, and the straw chain given
  its virtual dispatch back. The crate's crate-side arithmetic wrapping and the
  two 20-byte-deep `delete[]` shapes were the release-build traps it carried.
* `cnc_packet` (`PacketClass`) — the COMMS wire packet, and the consumer the
  field crate was migrated without.
* `cnc_ramfile` (`RAMFileClass`) — the last unit in the survey's ready bucket
  that needed nothing but a pre-pass, and the one that corrected the
  data-less-base prediction.
* `cnc_bfiofile` (`BufferIOFileClass`) — the last of the concrete-inheritance
  bucket, and the one that closed it: the base had to come along, because the
  module's own logic calls it.
* `cnc_xstraw` (`BufferStraw`/`FileStraw` and `BufferPipe`/`FilePipe`) — the E0038
  blocker itself, reopened. Its `File` halves had been dropped for want of a
  `FileClass` body; the same non-virtual stub that carried `bfiofile`'s base
  carries this one, which is the third independent confirmation of the property.
* `cnc_bmp8` (`BMP8`) — the first slice of a GDI module, the way `mixfile` was the
  first slice of a file module. Its reading and palette transform are the module;
  the GDI surface is a stub; and the shipped `~BMP8` does not compile, which is
  recorded rather than quietly fixed.
* `cnc_flasher` (`FlasherClass`) — the first `function.h` unit, and therefore the
  first of the 168-file blocker bucket (the tally then; superseded by
  `tools/gen_todo.py`'s `assert verdict blocked: includes function.h: 277` —
  REDALERT 159 + TIBERIANDAWN 118). It migrates because the umbrella was
  doing less for it than the survey recorded, and the recipe is the *measurement*
  (preprocess it and see what survives), not an exception.
* `cnc_facing` (`FacingClass`) — the second `function.h` unit, and the first to
  need a name with no shipped source at all. `ABS` reaches it only through the
  missing vendor `<wwlib32.h>`, so it is spelled as the macro its use site has to
  mean and the deviation is recorded rather than hidden.
* `cnc_fuse` (`FuseClass`) — the third, and the one whose closure brought the
  assembler with it: `Distance` is carved out of `COORD.CPP` and the file's
  assembler half is left alone, which is what also blocked the smaller `FLY.CPP`.
* `cnc_intro` (`Choose_Side`) — the fourth, found by running the measurement
  across *all* 286 `function.h` files rather than the four already tried (the 286
  was the tally then — superseded by `tools/gen_todo.py`'s `assert verdict
  blocked: includes function.h: 277 (REDALERT 159 + TIBERIANDAWN 118)`). Its
  closure is two symbols and its body is one assignment, and the interesting part
  is the constant the whole module rests on: `HOUSE_GOOD` is 8, measured by
  walking `Defines.H`'s enum.
* `cnc_intro_td` (`Choose_Side`) — the fifth, found by surveying the 118 Tiberian
  Dawn `function.h` files the previous turn had not measured. Its closure is four
  symbols, and it is a **twin** of `cnc_intro` with different constants: it
  assigns two globals rather than one and `HOUSE_GOOD` is 0, not 8. The two
  crates exist because the two units share a name and nothing else.
* `cnc_ipx95` (the IPX-unavailable stub path) — the sixth, and the first whose
  closure carries no behaviour at all: two spellings (`BOOL`, `__stdcall`) and
  fifteen constant-returning functions. The unit's whole behaviour is its
  constants, and those constants disagree with each other in a way the caller
  branches on.
* `cnc_fly` (`FlyClass`) — the eleventh, and the second whose recorded wall was
  a *misdiagnosis*: "raw MSVC `__asm`, no route that does not reach the
  assembler" was true of the shipped file and false of the wall, because every
  instruction is a 16-bit integer operation. Its harness sweeps `div`, the
  throttle, forty frames of accumulator at every ceiling, the edge and every
  facing — 26,184 comparisons — and pins the accumulator's carry wrapping back
  past the pixel on frame 5.
* `cnc_coord` (the coordinate system) — the tenth, and the first that was
  recorded against **MSVC inline assembly**, which turned out to be a pure
  integer expression: `calcx`/`calcy` verified against the real instructions over
  67,708,864 parameter pairs. It also carried the umbrella-with-nothing-reached
  shape `face` had, and its harness caught the packed widths and the 7-bit cell
  bitfields.
* `cnc_door` (`DoorClass`) — the ninth, and the first that needed a *vendor
  header repaired*: `FTIMER.H` carries a genuine C++ defect (a derived template
  reaching a dependent base's members unqualified, 19 errors to 0 by qualifying
  exactly the sites the compiler names) and reaches `<conio.h>`, the DOS console
  header, which the closure stub supplies instead.
* `cnc_face` (`Desired_Facing8`, `Desired_Facing256`) — the eighth, and the first
  with no closure work at all: the umbrella contributed nothing, so it is dropped
  and the module's own header is added. Its differential harness caught an ABI
  defect the Rust tests could not — an `extern "C" fn -> u8` leaving the upper
  return bits unguaranteed — which the 2401-pair grid sweep found and the axis
  cases did not. The Red Alert copy of `PACKET.CPP` is
  compiled out with `#if (0)`; the Tiberian Dawn copy is live code, and it is
  the last unit in the survey's ready bucket that a translation could reach.
  See the case study above for what it needed, and for the list-order surprise
  the shipped `Add_Field` carries.
* `cnc_field` (`FieldClass`) — one typed field of the network packet wire. Its
  header reaches into `<winsock.h>` for the byte-order convention, which the
  win32shim deliberately does not provide because the modules that really need
  `<winsock.h>` call the sockets API and cannot be migrated by translation
  alone. This one wants only the convention, so `tools/prepare_field.py` routes
  it at `<arpa/inet.h>` and pins the Win32 `long` to 32 bits — the field records
  `sizeof(data)` as its size, so an unpinned `long` field would be eight bytes
  wide on a wire that carries four.
* `tools/categorize_modules.py` now flags TUs whose whole body is inside
  `#if (0)`. The shipped source compiles 44 of them out, including
  `PACKET.CPP` — the only consumer of `FieldClass`, which is why the field
  module is migrated without it. cpp2rust emits a bare preamble for such a file
  and says nothing, so before this a translation run on one looked like a tool
  failure rather than a dead module. (The 26 was the first survey's tally — the
  18 never-defined-symbol units the preprocessor found bring it to 44 —
  superseded by `tools/gen_todo.py`'s `assert verdict compiled out (#if (0)):
  44 (REDALERT 37 + TIBERIANDAWN 7)`.)
* `cnc_pkpipe` found the pipe-side mirror of the straw's trap: `Put_To` on the
  base prefix links `ChainTo` directly, skipping the embedded blowfish pipe the
  original chains in, so the payload leaves unencrypted. The shim has to enter
  through the derived override, not the base.
  engine inside it, which is where the Win32 `digit` width pin stopped being a
  footnote: without it the DER decode loses half the modulus and the key
  exchange cannot work at all. It also needed the base prefix aligned across
  every segment and a `memmove` that cpp2rust lowered as a non-overlapping
  copy.
* `cnc_ini` (`INIClass`) — the closure every other module reads its settings
  from, and the first one with **two** dispatch families in it (`Load` reads
  through the straw chain, `Save` writes through the pipe chain). It is also
  the closure that carried `listnode.h`: `List<T>`/`Node<T>` derive from
  `GenericList`/`GenericNode`, whose sentinels cpp2rust leaves unlinked, so
  `Ini::new()` links them in place (a `Default` that linked a local would hand
  out links into a dead stack frame — see the destructors below).
* `cnc_shastraw`/`cnc_shapipe` and `cnc_rndstraw` — which between them found
  the release-build lesson `cnc_sha` already documents: a C++ `const` method
  that caches into the engine (`SHAStraw::Result`) must live in an
  `UnsafeCell`, because a `*mut` derived from `&self` is undefined behaviour
  and the digest silently becomes zeros in release builds. The pipe-family
  prefix cast in `patch_pipe_inherited.py` was made a raw pointer for the same
  reason (a live `&mut` alias of `self` lets the optimizer reorder derived
  writes around base calls).

`tools/categorize_modules.py` and `tools/trial_batch.py` survey the whole tree.
The categoriser sorts every `.CPP` into "hybrid-ready" and "blocked by ..."
buckets; the trial batch actually runs cpp2rust over each candidate against the
prepared lowercase tree and reports the output size, to tell a real slice from
one whose header closure is hopeless.

The survey result is the important finding for planning: of 275 Red Alert and 161
Tiberian Dawn translation units, **57 Red Alert and 3 Tiberian Dawn files are
hybrid-ready**, and the rest are not — 168/118 Red Alert and Tiberian Dawn files
include `function.h`, the header that pulls in the whole object model, plus
17/24 by bitfields, 3 by `goto`, 3/2 by inheritance, 2 by `virtual`, and 19/7
are compiled out entirely (`#if (0)`, so translating them yields a bare
preamble — `PACKET.CPP`, the only consumer of `FieldClass`, is one of those).
(These were the first survey's tallies, kept as the record of that turn —
superseded by `tools/gen_todo.py`'s classifier lines: `top-level-units (.CPP):
428 (REDALERT 271 + TIBERIANDAWN 157)`, `verdict hybrid-ready: 57 (REDALERT 53 +
TIBERIANDAWN 4)`, `verdict blocked: includes function.h: 277 (REDALERT 159 +
TIBERIANDAWN 118)`, `verdict compiled out (#if (0)): 44 (REDALERT 37 +
TIBERIANDAWN 7)`.)
Of the survivors, only about a third survive a real cpp2rust run, because their
header closures include platform headers that need an i686 target to parse.

The asset/codec layer is the right beachhead: it is called by the game, it is
easy to differential-test, and replacing it removes no game logic.

## Adding a module

1. Copy the `.cpp` and its header into `cpp/extracted/<module>/` (lowercase
   names).
2. Remove `function.h`-style umbrella includes; keep only the module's own
   header and `<...>` includes.
3. Scan for `:6;`-style bitfields, `: public`, `virtual`, `goto`, and rewrite
   them. Pin `long`/`unsigned long` to 32 bits if the module targets Win32 --
   and pin it in **every** source the closure carries, not just the module's own:
   a closure that drags the CRC engine, the RNG, the SHA digest, `mp`'s digit and
   the blowfish tables in with it needs each of their pins, and the width that is
   missing is the one that corrupts data silently.
4. Translate, normalise, wrap, and add a differential harness under
   `cpp/harness/`. Pull real asset bytes into it through `mixsample.h`.
5. Review the generated code for the four non-obvious hazards: bitfields
   (silently wrong layout), unaligned accesses (`read_unaligned` /
   `write_unaligned`), signed overflow (`wrapping_*`), and pointers that fall
   outside the allocation (`wrapping_offset`). Add a patch script with
   assertions for any that apply.
6. A module is not done until it has **both** halves of the evidence: a
   differential harness (`cpp/harness/<module>_diff.cpp`) that runs the
   original C++ and the translation over the same bytes, and Rust-side tests
   (`rust/<crate>/tests/parity.rs`) that pin the expected values. Two crates
   shipped with a harness and no Rust tests and were caught by an audit, not by
   a test.
7. **The globals make tests serialise.** Three translated modules own state the
   shipped code keeps process-wide, and a test suite that ran those modules'
   tests concurrently raced on it: `cnc_shape`'s two shape globals, the five
   modulus-preparation globals the `mp` modular family reads, and `cnc_mixfile`'s
   static archive list (every constructor links into it, and `Offset` searches
   the whole list, so one test's lookup can be answered by another test's
   archive). All three are now guarded by a `Mutex` the affected tests hold.
   Two of them were *flaky* — they passed in isolation and failed roughly one
   workspace run in five, and `cargo test -p <crate>` never saw it. Which is why
   the contract is the whole-workspace run, twice, in both profiles: the
   per-module run is exactly where this class of bug hides.
7. Add a `tools/regen_<module>.sh` and check in both the **raw** cpp2rust output
   (`rust/<crate>/generated/*.raw.rs`) and the normalised file, so a
   re-translation can be diffed and re-run reproducibly. `tools/reproduce_all.sh`
   then re-runs every one of them and fails unless each reproduces its checked-in
   file byte for byte -- that is the contract, and it is what caught the four
   closures whose post-steps had silently stopped matching (the base-impl brace,
   the `}}` collapse, and one `cnc_` prefix the normaliser added in front of a
   patched-out call).

## Reproduce

```bash
cd rust && cargo test                 # Rust unit tests (debug)
cd rust && cargo test --release       # ... and release -- several of these bugs
                                     # only appear once the optimiser runs
cd .. && cpp/harness/run.sh           # C++ vs Rust differential test
cd .. && tools/reproduce_all.sh       # every regen_*.sh must reproduce its
                                     # checked-in generated.rs byte for byte
```

The third command is the one that catches drift: cpp2rust's physical layout
varies from run to run, and the per-module patches anchor on shape, so a patch
whose patterns no longer match fails there rather than in a reviewer's diff. All
99 reproduce today (the 45 was a stale tally — superseded by
`tools/gen_todo.py`'s `assert regen-scripts: 99`).

(The contract results themselves are rowed in `TODO.md` — the generated count
ledger that `tools/gen_todo.py` regenerates from the sources of truth and
asserts on every run. Its harness row, `TODO.md:38`, still carries
`cpp/harness/run.sh`'s checks total as hand-written prose; a later plan todo
generates that row, and its reconciliation completes there.)

### Regenerating the CRC slice

```bash
CPP2RUST=/path/to/cpp2rust tools/regen_crc.sh
```

The script writes a temporary `compile_commands.json`, translates with
`--model=unsafe`, normalises, applies the semantic fixes, and archives the raw
output in `rust/cnc_crc/generated/crc.raw.rs`. Re-running it must reproduce the
checked-in `rust/cnc_crc/src/generated.rs` byte for byte. cpp2rust needs `clang`
and `rustfmt` on `PATH`, and it needs `~/.cargo/bin` there too.

### Regenerating the LCW slice

```bash
CPP2RUST=/path/to/cpp2rust tools/regen_lcw.sh
```

Same contract, same guarantees, and it writes `rust/cnc_lcw/generated/lcw.raw.rs`.
`tools/regen_crc.sh`, `tools/regen_random.sh` and `tools/regen_fixed.sh` follow
the same pattern; regenerating a slice must reproduce the checked-in
`generated.rs` byte for byte, and for `fixed` it must still pass
`tools/patch_fixed_output.py` (which asserts it found the two shift statements).
