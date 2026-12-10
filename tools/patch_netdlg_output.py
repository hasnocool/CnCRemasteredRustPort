#!/usr/bin/env python3
"""Apply the closure-specific fixes the `netdlg` translation needs.

`REDALERT/NETDLG.CPP` is measured at 6 own live lines
(`tools/measure_units.py --defines shipped`): the `//PG` stubs at the top of
the shipped file. `Destroy_Connection` has an empty body and the other five
-- `Process_Global_Packet`, `Client_Remote_Connect`,
`Server_Remote_Connect`, `Init_Network`, `Remote_Connect` -- each
`return false`. Everything after them is inside `#if (0) //PG` to EOF and
stays compiled out; `tools/prepare_netdlg.py` routes the umbrella at
`netdlg.h` + `netdlgstub.h`, whose forward declarations are the whole
closure (both types reach the unit only as never-dereferenced pointers).

So the patch is pure assertion -- there is no behaviour to fix, only
behaviour to lose if cpp2rust drops a stub:

1. **All six functions, asserted, with their shipped bodies.** Each
   predicate's body is exactly `return false;` and `Destroy_Connection`'s
   is empty. A translation that turned any of them into a real connect
   attempt would invent network behaviour the shipped game does not have.
2. **Both opaque types, asserted.** `GlobalPacketType` and
   `IPXAddressClass` survive as the empty structs cpp2rust lowers the
   forward declarations to -- the `Process_Global_Packet` signature needs
   both names.
3. **Nothing else.** No globals, no libc spellings, no buffers.

Usage: patch_netdlg_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# name -> shipped body shape: "empty" for Destroy_Connection, "false" else.
FUNCTIONS = {
    "Destroy_Connection": "empty",
    "Process_Global_Packet": "false",
    "Client_Remote_Connect": "false",
    "Server_Remote_Connect": "false",
    "Init_Network": "false",
    "Remote_Connect": "false",
}

TYPES = ("GlobalPacketType", "IPXAddressClass")


def assert_functions(text: str) -> None:
    for name, shape in FUNCTIONS.items():
        # The body runs from the first `{` after the signature to the next
        # item (or EOF); Destroy_Connection's empty body is `{}` on one line.
        head = re.search(r"pub unsafe fn %s_\d+\(" % re.escape(name), text)
        if head is None:
            raise SystemExit(
                "patch_netdlg_output: `%s` is missing; the shipped file "
                "defines exactly six live stubs and the unit is not "
                "complete without all of them" % name)
        rest = text[head.end():]
        nxt = re.search(r"\npub (?:unsafe fn|struct) ", rest)
        chunk = rest[:nxt.start()] if nxt else rest
        # Stub bodies hold no nested braces, so the first `}` closes them.
        body_m = re.search(r"\{(.*?)\}", chunk, re.S)
        if body_m is None:
            raise SystemExit(
                "patch_netdlg_output: `%s` has no readable body" % name)
        body = body_m.group(1).strip()
        if shape == "empty":
            if body:
                raise SystemExit(
                    "patch_netdlg_output: `Destroy_Connection`'s body is "
                    "`%s`, but the shipped stub is empty" % body)
        else:
            if body != "return false;":
                raise SystemExit(
                    "patch_netdlg_output: `%s`'s body is `%s`, but the "
                    "shipped stub is exactly `return false;` -- a real "
                    "connect attempt here would invent behaviour the "
                    "shipped game does not have" % (name, body))


def assert_types(text: str) -> None:
    for name in TYPES:
        if not re.search(r"pub struct %s;" % name, text):
            raise SystemExit(
                "patch_netdlg_output: the opaque `%s` struct is missing, "
                "so `Process_Global_Packet`'s signature cannot be spelled"
                % name)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_functions(text)
    assert_types(text)

    if re.search(r"\blibc::", text):
        raise SystemExit("patch_netdlg_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_netdlg_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_netdlg_output: %d bytes written to %s (all six stubs with "
          "their shipped bodies, both opaque types)" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
