#!/usr/bin/env python3
"""Post-process the cpp2rust output for `REDALERT/PK.CPP` (crate `cnc_pk`).

`PK.CPP` is 65 own live lines: the `PKey` class and nothing else. Its closure
is the key class (`pk.cpp`/`pk.h`), the `Int<PRECISION>` template it stores its
numbers in (`int.h`/`int.cpp`) and the long-precision engine behind it
(`mp.cpp`/`mp.h`), plus `straw.cpp` because `XMP_Randomize` calls
`Straw::Get`. There is no inheritance, no virtual dispatch and no class the
object model reaches, so this script asserts the shape the translation must
have instead of rewriting it:

1. **The digit width pin survived.** `mp.h` defines `digit` as `unsigned long`,
   which is 64 bits on this host and 32 bits on the Win32 target. The
   extraction is pinned to `uint32_t` by `tools/prepare_pk_digits.py`; the
   generated `Int_64_::reg` must be `[u32; 64]` (64 digits of 32 bits) and
   every XMP entry point must take `u32` digits. An unpinned build decodes a
   122-bit modulus as a 57-bit one and the key exchange cannot work.
2. **`Int<64>::Error` is defined by the shipped source.** `int.cpp` defines
   the template statics; cpp2rust lowers them to `OnceLock` cells. The patch
   asserts the cell is present and initialised to 0, rather than the hand
   written stand-in the `pkstraw` closure needed before `INT.CPP` was carried.
3. **The `PKey` shape is complete.** Constructor, block sizes, encode/decode
   and the two block loops must all be present; the patch refuses to emit a
   partial translation.
4. **`PKey::Generate` is the shipped no-op.** The body is inside `#if (0)` in
   `PK.CPP:245-320`, so the live function only touches its two out-parameters.
   The patch asserts no prime-generation code was resurrected.

Idempotent: it reads `src` and writes `dst` without depending on the file name.
"""
import sys
from pathlib import Path


def need(text: str, needle: str, what: str) -> None:
    if needle not in text:
        raise SystemExit(f"patch_pk_output: missing {what}: {needle!r}")


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_pk_output.py SRC DST", file=sys.stderr)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # 1. The Win32 digit pin: 64 digits of 32 bits.
    need(text, "pub struct Int_64_ {\n    reg: [u32; 64],", "Int_64_ reg array")
    need(text, "pub unsafe fn XMP_Init_", "XMP_Init")
    need(text, "pub unsafe fn XMP_DER_Encode_", "XMP_DER_Encode")
    need(text, "pub unsafe fn XMP_DER_Decode_", "XMP_DER_Decode")
    need(text, "pub unsafe fn xmp_exponent_mod_", "XMP_Exponent_Mod")
    if "unsigned long" in text or "[u64; 64]" in text:
        raise SystemExit("patch_pk_output: digit width was not pinned to 32 bits")

    # 2. The template statics, defined by the shipped int.cpp.
    need(text, "pub static Error_9:", "Int<64>::Error cell")
    need(text, "Error_9_SyncCell(unsafe {  0", "Int<64>::Error initial value")
    need(text, "pub static Carry_10:", "Int<64>::Carry cell")
    need(text, "pub static Borrow_11:", "Int<64>::Borrow cell")
    if "LazyCell::force_mut(&mut *&raw mut Error_9)" in text:
        raise SystemExit("patch_pk_output: Error_9 was left as a raw LazyCell")

    # 3. The complete PKey surface.
    need(text, "pub struct PKey {", "PKey struct")
    need(text, "Modulus: Int_64_,", "PKey::Modulus")
    need(text, "Exponent: Int_64_,", "PKey::Exponent")
    need(text, "BitPrecision: i32,", "PKey::BitPrecision")
    for name in (
        "construct_1",
        "Plain_Block_Size",
        "Crypt_Block_Size",
        "Block_Count",
        "Fast_Exponent",
        "Encode_Modulus",
        "Encode_Exponent",
        "Decode_Modulus",
        "Decode_Exponent",
        "Generate",
        "Encrypt",
        "Decrypt",
    ):
        need(text, f"pub unsafe fn {name}(", f"PKey::{name}")

    # 4. Generate is the shipped no-op: no prime machinery was resurrected.
    for forbidden in ("Generate_Prime", "Randomize(", "Inverse("):
        if forbidden in text:
            raise SystemExit(
                f"patch_pk_output: {forbidden} came back; Generate's body is #if (0)"
            )

    # 5. Drop the random-straw declarations. `pk.cpp` includes rndstraw.h for
    #    the `#if (0)` body of `Generate`, so cpp2rust emits `RandomClass` and
    #    `RandomStraw` with no translation unit defining their methods. They
    #    are not part of this unit and their presence breaks the build.
    start = text.find("pub type anon_18 = u32;")
    marker = "/// `Send + Sync` wrapper for a lowered C++ static's value."
    end = text.find(marker, start)
    if start < 0 or end < 0:
        raise SystemExit("patch_pk_output: random-straw segment not found")
    text = text[:start] + text[end:]
    for gone in ("RandomClass", "RandomStraw", "anon_18", "anon_19"):
        if gone in text:
            raise SystemExit(f"patch_pk_output: {gone} survived the cut")

    # 6. Stable ABI: the raw structs are repr(C) and the key is Copy.
    need(text, "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct PKey {", "PKey repr(C)")
    need(text, "#[repr(C)]\n#[derive(Copy, Clone)]\npub struct Int_64_ {", "Int_64_ repr(C)")

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
