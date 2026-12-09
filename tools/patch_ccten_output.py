#!/usr/bin/env python3
"""Post-steps for the ``cnc_ccten`` translation.

``CCTEN.CPP``'s live unit is only the nine fallbacks -- ``TEN`` is 0 in the
shipped build -- so the translation is nine tiny bodies and this pass is pure
shape work: it asserts the shipped shape before writing and then passes the
file through unchanged.

Pinned shape:

* ``Init_TEN_0() -> i32`` is exactly ``return (1);`` (`CCTEN.CPP:67-105`, the
  ``#else`` at ``:103-105``).
* ``Shutdown_TEN_1`` is empty (`:125-151`; the body is inside ``#if(TEN)`` and
  ends at ``:150``).
* ``Connect_TEN_2`` is exactly ``return;`` (`:170-337`, the ``#else`` at
  ``:335-337``).
* ``Destroy_TEN_Connection_3(i32, i32)`` carries both self-assignments
  (`:358-427`, the ``#else`` at ``:423-427``).
* ``Debug_Mono_4`` and ``Send_TEN_Win_Packet_5`` are empty (`:446-462`,
  `:481-510`).
* ``Send_TEN_Alliance_6(char *, int)`` carries both self-assignments
  (`:531-547`, the ``#else`` at ``:544-547``).
* ``Send_TEN_Out_Of_Sync_7`` and ``Send_TEN_Packet_Too_Late_8`` are empty
  (`:567-571`, `:591-595`).

Usage: patch_ccten_output.py SRC DEST
"""
import sys
from pathlib import Path

EXPECTED = '''use std::ffi::{c_char};
pub unsafe fn Init_TEN_0() -> i32 {
    return (1);
}
pub unsafe fn Shutdown_TEN_1() {}
pub unsafe fn Connect_TEN_2() {
    return;
}
pub unsafe fn Destroy_TEN_Connection_3(mut id: i32, mut error: i32) {
    id = id;
    error = error;
}
pub unsafe fn Debug_Mono_4() {}
pub unsafe fn Send_TEN_Win_Packet_5() {}
pub unsafe fn Send_TEN_Alliance_6(mut whom: *mut c_char, mut ally: i32) {
    whom = whom;
    ally = ally;
}
pub unsafe fn Send_TEN_Out_Of_Sync_7() {}
pub unsafe fn Send_TEN_Packet_Too_Late_8() {}
pub unsafe fn __cpp2rust_init_globals() {}
'''


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    if "fn Init_TEN_0() -> i32" not in text:
        raise SystemExit("patch_ccten_output: the translation lost Init_TEN")
    if "fn Shutdown_TEN_1()" not in text:
        raise SystemExit("patch_ccten_output: the translation lost Shutdown_TEN")
    if "fn Connect_TEN_2()" not in text:
        raise SystemExit("patch_ccten_output: the translation lost Connect_TEN")
    if "fn Destroy_TEN_Connection_3(mut id: i32, mut error: i32)" not in text:
        raise SystemExit("patch_ccten_output: the translation lost "
                         "Destroy_TEN_Connection")
    if "fn Debug_Mono_4() {}" not in text:
        raise SystemExit("patch_ccten_output: Debug_Mono is not empty")
    if "fn Send_TEN_Win_Packet_5() {}" not in text:
        raise SystemExit("patch_ccten_output: Send_TEN_Win_Packet is not empty")
    if "fn Send_TEN_Alliance_6(mut whom: *mut c_char, mut ally: i32)" not in text:
        raise SystemExit("patch_ccten_output: the translation lost "
                         "Send_TEN_Alliance")
    if "fn Send_TEN_Out_Of_Sync_7() {}" not in text:
        raise SystemExit("patch_ccten_output: Send_TEN_Out_Of_Sync is not empty")
    if "fn Send_TEN_Packet_Too_Late_8() {}" not in text:
        raise SystemExit("patch_ccten_output: Send_TEN_Packet_Too_Late is not empty")
    for body in ("    return (1);", "    return;", "    id = id;\n    error = error;",
                 "    whom = whom;\n    ally = ally;"):
        if body not in text:
            raise SystemExit("patch_ccten_output: a shipped body was rewritten")

    text = text.strip("\n") + "\n"
    if text != EXPECTED:
        raise SystemExit("patch_ccten_output: the translation grew beyond the "
                         "nine shipped fallbacks")

    if "libc::" in text or "libcc2rs" in text:
        raise SystemExit("patch_ccten_output: a runtime binding survived")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ccten_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_ccten_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
