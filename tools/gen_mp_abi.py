#!/usr/bin/env python3
"""Generate the C ABI surface for `cnc_mp` from its generated translation.

`MP.CPP` publishes ~55 `XMP_*` functions. The crate's C ABI exposes every one
of them -- "complete, not minimal" -- so rather than hand-transcribing 55
signatures (and silently drifting out of sync on a re-translation), this
generates `rust/cnc_mp/src/abi.rs` from the signatures in
`rust/cnc_mp/src/generated.rs`.

Naming rule: the C symbol is `cnc_mp_` plus the generated name lowercased,
number suffix included (`XMP_Add_30` -> `cnc_mp_xmp_add_30`,
`xmp_exponent_mod_61` -> `cnc_mp_xmp_exponent_mod_61`). The number is cpp2rust's
disambiguation for overloads (XMP_Encode_12/XMP_Encode_15,
XMP_Randomize_68/XMP_Randomize_69); keeping it mechanical keeps the mapping
one-to-one and greppable in both directions.

Usage: gen_mp_abi.py [GENERATED] [OUT]
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_GENERATED = ROOT / "rust/cnc_mp/src/generated.rs"
DEFAULT_OUT = ROOT / "rust/cnc_mp/src/abi.rs"

SIG = re.compile(
    r"pub unsafe fn (\w+)\(([^)]*)\)\s*(?:->\s*([^\{]+?))?\s*\{",
    re.S,
)

PARAM = re.compile(r"([a-zA-Z_]\w*):\s*([^,]+)")


def snake(name: str) -> str:
    return name.lower()


def parse(generated: str):
    funcs = []
    for m in SIG.finditer(generated):
        name, params, ret = m.group(1), m.group(2), m.group(3)
        if not (name.startswith("XMP_") or name.startswith("xmp_")):
            continue
        if name in ("XMP_Mod_Mult_Clear_60",):
            pass
        plist = []
        if params.strip():
            for pm in PARAM.finditer(params):
                plist.append((pm.group(1), pm.group(2).strip()))
        funcs.append((name, plist, (ret or "").strip()))
    # Deduplicate by name (a signature can only appear once) but keep order.
    seen = set()
    out = []
    for f in funcs:
        if f[0] in seen:
            continue
        seen.add(f[0])
        out.append(f)
    return out


HEADER = '''//! Generated C ABI for every `XMP_*` function in the `MP.CPP` translation.
//!
//! DO NOT EDIT BY HAND: `tools/gen_mp_abi.py` writes this file from
//! `src/generated.rs`. The symbol for `XMP_Add_30` is `cnc_mp_xmp_add_30` --
//! the generated name lowercased, number suffix included, so the mapping is
//! mechanical and greppable in both directions.
//!
//! The three functions that take a `Straw &` (`XMP_Rabin_Miller_Test`,
//! `XMP_Randomize`) receive it as an opaque pointer; `cnc_mp_straw_*` in
//! `lib.rs` builds bare straws for it, which reproduce the base-class
//! behaviour a caller sees when no data source is chained upstream.

#![allow(non_snake_case)]
#![allow(clippy::missing_safety_doc)]
use std::ffi::c_char;
use super::generated::*;

'''

BODY = '''/// `{name}`.
///
/// # Safety
/// Every pointer parameter must reference `{precision_bytes}` readable bytes
/// for the stated precision, exactly as the original requires.
#[no_mangle]
pub unsafe extern "C" fn cnc_mp_{snake}({c_params}){c_ret} {{
    super::generated::{name}({args})
}}
'''


def main() -> int:
    generated_path = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_GENERATED
    out_path = Path(sys.argv[2]) if len(sys.argv) > 2 else DEFAULT_OUT
    funcs = parse(generated_path.read_text())
    if len(funcs) < 50:
        print("gen_mp_abi: only %d XMP functions found -- generated.rs "
              "looks wrong" % len(funcs), file=sys.stderr)
        return 1

    parts = [HEADER]
    for name, params, ret in funcs:
        c_params = ", ".join("%s: %s" % (pn, pt) for pn, pt in params)
        c_ret = " -> %s" % ret if ret else ""
        args = ", ".join(pn for pn, _ in params)
        # The doc comment's precision note is generic; name the pointer count.
        has_ptr = any(pt.startswith("*") for _, pt in params)
        body = BODY.format(
            name=name, snake=snake(name), c_params=c_params,
            c_ret=c_ret, args=args,
            precision_bytes="precision * 8" if has_ptr else "its declared length",
        )
        parts.append(body)

    out_path.write_text("".join(parts))
    print("gen_mp_abi: %d functions -> %s" % (len(funcs), out_path))
    return 0


if __name__ == "__main__":
    sys.exit(main())
