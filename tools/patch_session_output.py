#!/usr/bin/env python3
"""Post-cpp2rust fixes for REDALERT/SESSION.CPP (cnc_session).

  * `switch!(match ...)` in Trap_Object (the normaliser's switch
    lowering missed this site): plain `match`, dropping the
    macro call's closing paren;
  * the `Session` global's static-destructor registration (no
    such runtime helper in the generated crate; the destructor
    body is empty);
  * `*Session_21_get();` in init-globals: SessionClass is not
    Copy, so the forced-init touch drops the deref;
  * a `Count` for the PhoneEntry vector (the unit only calls it
    from `#if (0)` regions, so cpp2rust emitted no instantiation);
  * stable names for the suffixed recorder and Is_Mission_*
    free functions (the stub TU is translated first, so
    definitions and call sites share the suffixes).

Usage: patch_session_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def replace_n(text, old, new, expected, what):
    count = text.count(old)
    if count != expected:
        raise SystemExit("patch_session_output: %s occurs %d times, expected %d"
                         % (what, count, expected))
    return text.replace(old, new)


def main():
    src, dst = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    text = replace_n(text, "switch!(match (*this).TrapObjType {",
                     "match (*this).TrapObjType {", 1, "Trap_Object switch")
    text = replace_n(text,
        "        });\n    }\npub unsafe fn Compute_Unique_ID",
        "        }\n    }\npub unsafe fn Compute_Unique_ID",
        1, "Trap_Object switch close")
    # Arm-level C++ `break;` (16-space indent) is a no-op in a match.
    lo = text.index("pub unsafe fn Trap_Object")
    hi = text.index("pub unsafe fn Compute_Unique_ID", lo)
    seg, n = re.subn(r"(?m)^ {16}break;\n", "", text[lo:hi])
    if n != 7:
        raise SystemExit("patch_session_output: Trap_Object arm breaks %d, want 7" % n)
    text = text[:lo] + seg + text[hi:]

    text = replace_n(text,
        "            register_static_destructor(|| {\n                });\n",
        "", 1, "static destructor registration")

    text = replace_n(text, "    *Session_21_get();\n",
                     "    Session_21_get();\n", 1, "Session init touch")

    text = replace_n(text,
        "pub struct DynamicVectorClass_PhoneEntryClass_ptr_ {\n    Items: [*mut PhoneEntryClass; 64],\n    ActiveCount: i32,\n}\n",
        "pub struct DynamicVectorClass_PhoneEntryClass_ptr_ {\n    Items: [*mut PhoneEntryClass; 64],\n    ActiveCount: i32,\n}\n"
        "impl DynamicVectorClass_PhoneEntryClass_ptr_ {\n"
        "    pub unsafe fn Count(this: *const Self) -> i32 {\n"
        "        return ((*this).ActiveCount);\n"
        "    }\n"
        "}\n",
        1, "PhoneEntry Count")

    # Stable recorder/free-function names.
    text = re.sub(r"\b(CNC_SESSION_[A-Za-z_]+?)_\d+\b", r"\1", text)
    text = re.sub(r"\b(Is_Mission_Counterstrike)_\d+\b", r"\1", text)
    text = re.sub(r"\b(Is_Mission_Aftermath)_\d+\b", r"\1", text)
    text = re.sub(r"\b(Is_Mission_126x126)_\d+\b", r"\1", text)

    dst.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
