#!/usr/bin/env python3
"""Post-steps for the ``cnc_ccmpath`` translation.

``CCMPATH.CPP``'s live unit is only the four ``#else`` fallback bodies --
``MPATH`` is 0 in the shipped build -- so the translation is four one-liners
and the patch is pure shape work: it asserts the shipped shape before any
rewrite and then passes the file through unchanged.

1. All four translated functions carry their exact shipped signatures
   (``Init_MPATH_0() -> i32``, ``Shutdown_MPATH_1()``, ``Connect_MPATH_2()``,
   ``Destroy_MPATH_Connection_3(mut id: i32, mut error: i32)``).
2. ``Init_MPATH``'s body is exactly ``return (1);`` (`CCMPATH.CPP:53-93`, the
   ``#else`` branch at ``:89-91``).
3. ``Shutdown_MPATH``'s body is empty (`CCMPATH.CPP:111-138`; the whole body
   lives inside ``#if(MPATH)`` and ends at ``:137``).
4. ``Connect_MPATH``'s body is exactly ``return;`` (`CCMPATH.CPP:156-326`, the
   ``#else`` at ``:322-324``).
5. ``Destroy_MPATH_Connection`` carries both shipped self-assignments
   (`CCMPATH.CPP:345-415`, the ``#else`` at ``:410-414``).

Finishing checks: no ``libc::``-qualified name survives, braces balanced.

A translation that dropped or rewrote any fallback fails here. Usage:
patch_ccmpath_output.py SRC DEST
"""
import sys
from pathlib import Path

# The exact normalised translation, byte for byte (289 bytes, 12 lines).
SHIPPED = '''pub unsafe fn Init_MPATH_0() -> i32 {
    return (1);
}
pub unsafe fn Shutdown_MPATH_1() {}
pub unsafe fn Connect_MPATH_2() {
    return;
}
pub unsafe fn Destroy_MPATH_Connection_3(mut id: i32, mut error: i32) {
    id = id;
    error = error;
}
pub unsafe fn __cpp2rust_init_globals() {}
'''


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    # Assert the shipped shape before any rewrite.
    if "fn Init_MPATH_0() -> i32" not in text:
        raise SystemExit("patch_ccmpath_output: the translation lost Init_MPATH")
    if "fn Shutdown_MPATH_1()" not in text:
        raise SystemExit("patch_ccmpath_output: the translation lost Shutdown_MPATH")
    if "fn Connect_MPATH_2()" not in text:
        raise SystemExit("patch_ccmpath_output: the translation lost Connect_MPATH")
    if "fn Destroy_MPATH_Connection_3(mut id: i32, mut error: i32)" not in text:
        raise SystemExit("patch_ccmpath_output: the translation lost "
                         "Destroy_MPATH_Connection")
    if "    return (1);\n}" not in text:
        raise SystemExit("patch_ccmpath_output: the translation lost 'return (1);'")
    if "pub unsafe fn Shutdown_MPATH_1() {}" not in text:
        raise SystemExit("patch_ccmpath_output: Shutdown_MPATH's body is not empty")
    if "    return;\n}" not in text:
        raise SystemExit("patch_ccmpath_output: the translation lost 'return;'")
    if "    id = id;\n    error = error;\n}" not in text:
        raise SystemExit("patch_ccmpath_output: the translation lost the shipped "
                         "self-assignments")

    text = text.strip("\n") + "\n"
    if text != SHIPPED:
        raise SystemExit("patch_ccmpath_output: the translation grew beyond the "
                         "four shipped fallbacks")

    if "libc::" in text:
        raise SystemExit("patch_ccmpath_output: a libc-qualified name survived")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ccmpath_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_ccmpath_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    sys.exit(main())
