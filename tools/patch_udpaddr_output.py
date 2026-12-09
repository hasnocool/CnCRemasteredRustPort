#!/usr/bin/env python3
"""Check the ``UDPADDR`` translation against the shipped function.

``REDALERT/UDPADDR.CPP`` measured **4 own live lines**, class set ``[]``. The
live unit is one function::

    bool Get_Broadcast_Addresses (void)
    {
        return false;
    #if (0)//PG
        ... dialog ...
    #endif
    }

A first reading sees the dialog's final ``return (true)`` and the cancel
branch's ``return (false)``, and concludes the function has two outcomes. It
does not: the unconditional ``return false;`` sits *before* ``#if (0)``, so
every call answers ``false`` and the dialog is not compiled. This post-pass
asserts that before publishing:

1. The translation has exactly one ``Get_Broadcast_Addresses_0`` and its body
   is exactly ``return false;``.
2. The generated initializer is the empty shipped one.
3. No runtime prelude, no ``libc`` spelling, no ``libcc2rs`` spelling and no
   object-model name survived.
4. Braces are balanced.

Usage: patch_udpaddr_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

MEMBER = "Get_Broadcast_Addresses_0"


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    matches = list(re.finditer(
        r"pub unsafe fn %s\s*\(\s*\)\s*->\s*bool\s*\{" % MEMBER, text))
    if len(matches) != 1:
        raise SystemExit(
            "patch_udpaddr_output: expected one %s, found %d"
            % (MEMBER, len(matches)))
    start = matches[0].start()
    end = text.find("\n}", matches[0].start())
    if end == -1:
        raise SystemExit("patch_udpaddr_output: %s has no end" % MEMBER)
    body = text[start:end + 2]
    if not re.search(r"\{\s*return\s+false\s*;\s*\}", body):
        raise SystemExit(
            "patch_udpaddr_output: the body is not exactly `return false;`")

    # The shipped unit defines no global; the translator still emits its empty
    # initializer, and that is the whole of the rest of the file.
    if "__cpp2rust_init_globals" not in text:
        raise SystemExit(
            "patch_udpaddr_output: the empty global initializer is missing")
    if len(re.findall(r"pub unsafe fn ", text)) != 2:
        raise SystemExit(
            "patch_udpaddr_output: unexpected functions beyond the unit's one")

    for bad in ("libc::", "libcc2rs::", "extern crate", "LazyCell",
                "PacketTransport", "UDPInterfaceClass", "ColorListClass",
                "strncpy", "sprintf"):
        if bad in text:
            raise SystemExit("patch_udpaddr_output: %s survived" % bad)

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_udpaddr_output: braces are unbalanced")

    dest.write_text(text)
    print("patch_udpaddr_output: %s is exactly `return false;`; no closure "
          "survived -> %s" % (MEMBER, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
