#!/usr/bin/env python3
"""Finish the ``lzw`` translation: assert the shipped engine and pin its entry
points.

``REDALERT/LZW.CPP`` is the LZW engine: the ``LZWEngine`` class and the two free
functions ``LZW_Compress`` / ``LZW_Uncompress``. cpp2rust translates the whole
closure (the engine plus ``Buffer`` / ``Straw`` / ``Pipe`` and their buffer
terminators) with no rewrite needed; the only residual is the numeric suffix it
assigns to the free functions, which shifts whenever the closure changes.

The assertions are the shipped shape: the 5021-entry dictionary, the 5021-byte
decode stack, the code-class fields, the five engine constants, and every entry
point.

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

    if text.count("{") != text.count("}"):
        raise SystemExit("patch_lzw_output: braces are unbalanced")

    Path(sys.argv[2]).write_text(text)
    print("patch_lzw_output: shipped engine asserted (5021-entry dictionary, "
          "5021-byte decode stack, five constants); free entry points pinned; "
          "braces balanced")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
