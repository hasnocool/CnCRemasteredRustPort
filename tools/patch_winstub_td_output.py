#!/usr/bin/env python3
"""Semantic fixes the WINSTUB translation needs. Usage: IN.rs OUT.rs

1. **SEEK constants.** cpp2rust keeps the libc spelling
   (`::libc::SEEK_SET`/`SEEK_END`); replaced with the host stdio
   values both sides compile against.
2. **Pool end pointer.** `&pool[POOL_SIZE]` is one past the end in C++;
   spelled as a raw add so Rust does not bounds-panic on the address.
3. **Win32 width pins.** WPARAM (UINT_PTR) and LPARAM (LONG_PTR) are
   32-bit on Win32 and DLGPROC is pointer-sized; a re-translation that
   says `i64`/`usize` lost the pin and must fail loudly rather than
   silently double the recorder globals' width (mirrors
   patch_shape_output.py).
"""
import sys
from pathlib import Path

REQUIRED = (
    # The recorder globals must carry the Win32 32-bit widths.
    "CNC_Winstub_PostLastW_36_SyncCell<u32>",
    "CNC_Winstub_PostLastL_37_SyncCell<i32>",
    "wparam: u32",
    "lparam: i32",
    # DLGPROC is pointer-sized.
    "dlgprc: *mut c_void",
)

FORBIDDEN = (
    # A 64-bit `long`/`intptr_t` means the Win32 width pin was lost.
    "SyncCell<i64>",
    "SyncCell<usize>",
    "dlgprc: i64",
)


# Doc comments are allowed to name what was replaced; code is not.


def code_without_comments(text: str) -> str:
    return "\n".join(
        line for line in text.split("\n") if not line.lstrip().startswith("///")
    )


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    for name in REQUIRED:
        if name not in text:
            raise SystemExit(f"patch_winstub_td: {name!r} missing from the translation")
    code = code_without_comments(text)
    for name in FORBIDDEN:
        if name in code:
            raise SystemExit(f"patch_winstub_td: {name!r} survived the normaliser")

    for name, value, want in (("SEEK_SET", "0", 1), ("SEEK_END", "2", 2)):
        old = f"::libc::{name}"
        n = text.count(old)
        if n != want:
            raise SystemExit(f"patch_winstub_td: {old} found {n}, want {want}")
        text = text.replace(old, value)
    old = "&mut pool[(2048) as usize] as *mut u8"
    n = text.count(old)
    if n != 6:
        raise SystemExit(f"patch_winstub_td: pool end found {n}, want 6")
    text = text.replace(old, "pool.as_mut_ptr().add(2048)")
    # cpp2rust/normalise can leave trailing spaces (e.g. inside the
    # multi-line `SyncCell(unsafe {` initialisers); CI rejects them.
    text = "\n".join(line.rstrip() for line in text.split("\n"))
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
