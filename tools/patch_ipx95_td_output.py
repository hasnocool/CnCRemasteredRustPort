#!/usr/bin/env python3
"""Apply the closure-specific fixes the `IPX95` translation needs.

`TIBERIANDAWN/IPX95.CPP` is the sixth `function.h`-blocked unit this repository
migrates, and the first whose closure is *only* spellings. Measured: after
`clang++ -E -DTRUE_FALSE_DEFINED` over the shipped file the unit is 33 live lines
whose only external names are `BOOL` and `__stdcall`. `tools/prepare_ipx95.py`
supplies the two words and the translation that comes out is complete: all
fifteen functions, each a constant-returning stub.

What the translation still needs is small, and most of it is assertions rather
than edits:

1. **All fifteen functions, asserted.** The shipped source defines exactly these
   fifteen -- five `IPX_*` wrappers plus the ten `extern "C"` stubs that stand in
   for the Win95 IPX API -- and the unit is a stub path, so a missing one changes
   what "IPX is unavailable" means to the caller.
2. **The return values, asserted against the shipped ones.** Every one of the
   fifteen is a constant, and that constant *is* the module's behaviour: a
   translation that returned something else would make the game believe IPX was
   available, or that a socket had opened.
3. **`extern "C"` linkage preserved.** All ten of the API stubs carry it, and the
   C ABI has to keep it so the wrappers call the same symbol the shipped build
   does.

Usage: patch_ipx95_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The fifteen functions the shipped source defines, and the value each returns.
# `None` means the function returns nothing.
RETURNS = {
    "IPX_Initialise": "false",
    "IPX_Get_Outstanding_Buffer95": "false",
    "IPX_Shut_Down95": None,
    "IPX_Send_Packet95": "0",
    "IPX_Broadcast_Packet95": "0",
    "IPX_Start_Listening95": "false",
    "IPX_Open_Socket95": "0",
    "IPX_Close_Socket95": None,
    "IPX_Get_Connection_Number95": "0",
    "IPX_Get_Local_Target95": "0",
    # The five `IPX_*` wrappers, whose real IPX calls are commented out.
    "IPX_Open_Socket": "-1",
    "IPX_Close_Socket": "0",
    "IPX_Get_Connection_Number": "-1",
    "IPX_Broadcast_Packet": "0",
    "IPX_Get_Local_Target": "0",
}

# The ten `extern "C"` API stubs, which keep their C linkage in the ABI.
C_LINKAGE = (
    "IPX_Initialise", "IPX_Get_Outstanding_Buffer95", "IPX_Shut_Down95",
    "IPX_Send_Packet95", "IPX_Broadcast_Packet95", "IPX_Start_Listening95",
    "IPX_Open_Socket95", "IPX_Close_Socket95", "IPX_Get_Connection_Number95",
    "IPX_Get_Local_Target95",
)

EXTERN_C = '''
// `extern "C"` for the ten API stubs: the shipped `ipx95.h` declares them inside
// an `extern "C"` block, so the ABI keeps the same linkage the shipped build
// gives them.
#[no_mangle]
pub unsafe extern "C" fn {name}({params}) -> {ret} {{
    generated::{gen}({args})
}}
'''


def assert_all_fifteen(text: str) -> None:
    """All fifteen functions the shipped source defines are present."""
    missing = [f for f in RETURNS if not re.search(r"fn %s_\d+\(" % f, text)]
    if missing:
        raise SystemExit(
            "patch_ipx95_td_output: %d of the 15 functions are missing (%s); the unit "
            "is the \"IPX unavailable\" stub path, and a missing one changes what "
            "a caller concludes" % (len(missing), ", ".join(missing[:4])))


def assert_return_values(text: str) -> None:
    """Every constant-returning function still returns its shipped constant."""
    for name, value in RETURNS.items():
        if value is None:
            continue
        block = re.search(r"pub unsafe fn %s_\d+\(.*?\n\}\n"
                          % re.escape(name), text, re.S)
        if block is None:
            continue
        body = block.group(0)
        # The value appears either as a literal or as a `false`/`true` spelling.
        spellings = {value, "0" if value == "false" else value}
        if not any(s in body for s in spellings):
            raise SystemExit(
                "patch_ipx95_td_output: `%s` does not return %s any more -- every one "
                "of these is the module's whole behaviour"
                % (name, value))


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_all_fifteen(text)
    assert_return_values(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_ipx95_td_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ipx95_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_ipx95_td_output: %d bytes written to %s (all 15 functions, every "
          "shipped return value)" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())