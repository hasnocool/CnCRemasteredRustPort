#!/usr/bin/env python3
"""Semantic fixes the WINSTUB translation needs. Usage: IN.rs OUT.rs

1. **SEEK constants.** cpp2rust keeps the libc spelling
   (`::libc::SEEK_SET`/`SEEK_END`); replaced with the host stdio
   values both sides compile against.
2. **Pool end pointer.** `&pool[POOL_SIZE]` is one past the end in C++;
   spelled as a raw add so Rust does not bounds-panic on the address.
"""
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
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
    dst.write_text(text)
    print(f"{src.name} -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
