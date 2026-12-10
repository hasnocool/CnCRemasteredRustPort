#!/usr/bin/env python3
"""Finish the ``lzw`` translation: assert the shipped engine and pin its entry
points.

``REDALERT/LZW.CPP`` is the LZW engine: the ``LZWEngine`` class and the two free
functions ``LZW_Compress`` / ``LZW_Uncompress``. cpp2rust translates the whole
closure (the engine plus ``Buffer`` / ``Straw`` / ``Pipe`` and their buffer
terminators) with no rewrite needed; the only residuals are the numeric suffix
it assigns to the free functions, which shifts whenever the closure changes,
and the dictionary reset the normalizer drops (below).

The assertions are the shipped shape: the 5021-entry dictionary, the 5021-byte
decode stack, the code-class fields, the five engine constants, and every entry
point.

Reset restoration: the shipped ``LZWEngine`` constructor calls ``Reset()``,
which marks every dictionary entry unused (``CodeValue = -1``). cpp2rust puts
that call in the default constructor, and ``tools/normalize_cpp2rust.py``
strips default-constructor calls on the theory that zeroed storage is
equivalent -- true for plain data, false here: a zeroed entry has
``CodeValue == 0``, so no slot ever reads as unused, ``Find_Child_Node``
probes the whole table and returns -1 for every lookup, and compression never
creates a dictionary entry. The ``cnc_lzwstraw`` translation of the same
engine kept the call; this patch restores it in the two free functions, which
is exactly where the shipped constructor runs.

Usage: patch_lzw_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

MEMBERS = (
    "LZWEngine::Reset",
    "LZWEngine::Compress",
    "LZWEngine::Uncompress",
    "LZWEngine::Find_Child_Node",
    "LZWEngine::Decode_String",
    "LZWEngine::Make_LZW_Hash",
)

FREE = ("LZW_Compress", "LZW_Uncompress")


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_lzw_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()

    if "pub struct LZWEngine {" not in text:
        raise SystemExit("patch_lzw_output: `LZWEngine` is missing")
    for needle, what in (
        ("dict: [LZWEngine_CodeClass; 5021]", "the 5021-entry dictionary"),
        ("decode_stack: [c_char; 5021]", "the 5021-byte decode stack"),
        ("pub CodeValue: i16", "CodeClass.CodeValue"),
        ("pub ParentCode: i16", "CodeClass.ParentCode"),
        ("pub CharValue: c_char", "CodeClass.CharValue"),
        ("anon_0_BITS: anon_0 = 12", "BITS = 12"),
        ("anon_0_MAX_CODE: anon_0 = 4095", "MAX_CODE = 4095"),
        ("anon_0_FIRST_CODE: anon_0 = 257", "FIRST_CODE = 257"),
        ("anon_0_END_OF_STREAM: anon_0 = 256", "END_OF_STREAM = 256"),
        ("anon_0_TABLE_SIZE: anon_0 = 5021", "TABLE_SIZE = 5021"),
    ):
        if needle not in text:
            raise SystemExit(
                "patch_lzw_output: %s is missing (%r)" % (what, needle))
    for member in MEMBERS:
        name = member.split("::")[1]
        if not re.search(r"(?:pub )?unsafe fn %s\(" % re.escape(name), text):
            raise SystemExit(
                "patch_lzw_output: `%s` is missing" % member)

    # Pin the two free entry points: the numeric suffix shifts whenever the
    # closure gains a function, and the wrapper should not churn with it.
    for base in FREE:
        text, count = re.subn(r"\b%s_\d+\b" % re.escape(base), base, text)
        if count < 1:
            raise SystemExit(
                "patch_lzw_output: `%s` was not renamed" % base)
        if re.search(r"\b%s_\d+\b" % re.escape(base), text):
            raise SystemExit(
                "patch_lzw_output: a `%s` suffix survived" % base)

    # Restore the dictionary reset the normalizer stripped with the default
    # constructor (see the module docstring): without it every dictionary
    # slot reads as used-but-zero and no entry is ever created.
    for base in FREE:
        needle = (
            "pub unsafe fn %s(inbuff: *const Buffer, outbuff: *const Buffer) "
            "-> i32 {\n    let mut lzw: LZWEngine = std::mem::zeroed();\n" % base
        )
        if text.count(needle) != 1:
            raise SystemExit(
                "patch_lzw_output: `%s` body is not the zeroed-engine shape"
                % base)
        text = text.replace(
            needle, needle + "    LZWEngine::Reset(&raw mut lzw);\n")

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_lzw_output: braces are unbalanced")

    Path(sys.argv[2]).write_text(text)
    print("patch_lzw_output: shipped engine asserted (5021-entry dictionary, "
          "5021-byte decode stack, five constants); free entry points pinned; "
          "braces balanced")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
