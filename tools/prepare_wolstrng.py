#!/usr/bin/env python3
"""Normalise the ``wolstrng`` extraction for cpp2rust.

``REDALERT/WOLSTRNG.CPP`` is the Westwood Online string table. Measured:
188 own live lines, and the live code is **187 ``const char[]`` definitions**
and nothing else -- no function, no class, no external name. The class set is
empty, so the recipe's step-1 gate passes.

The file is 804 lines; the shipped build defines ``ENGLISH``, so the live table
is the ``#ifdef ENGLISH`` arm and the German and French arms below the ``#else``
are compiled out. They are **kept as shipped** in the extraction: the extraction
is the shipped file with its includes routed, not a hand cut, so a reader can see
which arm is live and why.

What the pre-pass does:

1. routes ``#include "function.h"`` (the umbrella) at ``wolstrngstub.h`` and the
   shipped ``#include "WolStrng.h"`` at the extraction's ``wolstrng.h``;
2. gives ``wolstrng.h`` an include guard -- the shipped header has none -- and
   has it include the stub (the recipe's K1 step);
3. asserts the source still carries all 187 live entries and the header still
   declares exactly the same 187 names, character for character;
4. asserts the closure really is empty: the English arm mentions no identifier
   other than the entry names, ``const``/``char`` and the string literals;
5. compiles the extraction with **0 errors** under the exact flags
   ``compile_commands.json`` uses.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_wolstrng.py [DIR]
"""
import os
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = (Path(__file__).resolve().parent.parent / "cpp" / "extracted"
           / "wolstrng")

SHIPPED_DEFINES = ("TRUE_FALSE_DEFINED", "ENGLISH", "WIN32", "NDEBUG",
                   "_WINDOWS", "_USRDLL", "REDALERT_EXPORTS")

ENTRY = re.compile(
    r'^const char (TXT_WOL_[A-Z0-9_]+)\[\]\s*=\s*"((?:\\.|[^"\\])*)";', re.M)
DECL = re.compile(r'^extern const char (TXT_WOL_[A-Z0-9_]+)\[\]', re.M)

# Measured: `tools/measure_units.py REDALERT/WOLSTRNG.CPP` reports 188 own live
# lines, classes empty. 187 of them are definitions; the 188th is the `const`
# line of a definition whose initialiser wraps, counted by the protocol's
# line markers.
ENTRIES = 187


def english_arm(text: str) -> str:
    """The live `#ifdef ENGLISH` arm, without the `#else` and below."""
    start = text.index("#ifdef ENGLISH")
    end = text.index("#else", start)
    return text[start:end]


def run(cmd, root: Path):
    """Run with the locale pinned: clang's diagnostics name paths, and a
    localized cwd would change them."""
    return subprocess.run(cmd, capture_output=True, text=True,
                          errors="replace", timeout=180, cwd=root,
                          env=dict(os.environ, LC_ALL="C"))


def compile_errors(root: Path) -> int:
    cmd = ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w"]
    cmd += ["-D" + d for d in SHIPPED_DEFINES]
    cmd += ["-I", str(root), "-isystem",
            str(root.parent.parent / "win32shim"),
            "-c", "wolstrng.cpp", "-o", "/tmp/wolstrng.o"]
    out = run(cmd, root)
    if out.returncode != 0:
        first = out.stderr.strip().splitlines()
        raise SystemExit(
            "prepare_wolstrng: the extraction does not compile: %s"
            % (first[0] if first else "?"))
    return out.stderr.count("error:")


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not root.is_dir():
        print("prepare_wolstrng: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("wolstrng.cpp", "wolstrng.h", "wolstrngstub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_wolstrng: %s is missing" % (root / name))

    cpp = root / "wolstrng.cpp"
    # The extraction is not UTF-8 -- the compiled-out German and French arms
    # carry Latin-1 bytes -- so it is read and written as bytes. That is also
    # why the rewrite is a byte replacement: a text round trip would either
    # fail or silently transliterate the dead arms.
    raw = cpp.read_bytes()
    if b'#include "function.h"' in raw:
        old = b'#include "function.h"\n#include "WolStrng.h"'
        new = b'#include "wolstrngstub.h"\n#include "wolstrng.h"'
        if raw.count(old) != 1:
            raise SystemExit(
                "prepare_wolstrng: the two shipped includes are not adjacent "
                "exactly once")
        raw = raw.replace(old, new)
        cpp.write_bytes(raw)
    source = raw.decode("latin1")

    if '#include "function.h"' in source:
        raise SystemExit(
            "prepare_wolstrng: the umbrella `function.h` survived the routing")
    if '#include "wolstrngstub.h"' not in source:
        raise SystemExit(
            "prepare_wolstrng: the extraction lost its stub include")

    header = (root / "wolstrng.h").read_text()
    if '#include "wolstrngstub.h"' not in header:
        raise SystemExit(
            "prepare_wolstrng: wolstrng.h lost the stub include")
    if "#ifndef WOLSTRNG_H" not in header:
        raise SystemExit(
            "prepare_wolstrng: wolstrng.h lost its include guard")

    # The live arm is the 187 entries. The shipped `#pragma message` line is
    # the only other thing in it.
    entries = ENTRY.findall(english_arm(source))
    if len(entries) != ENTRIES:
        raise SystemExit(
            "prepare_wolstrng: the live English arm has %d entries, the shipped "
            "table has %d" % (len(entries), ENTRIES))
    names = dict(entries)
    if len(names) != ENTRIES:
        raise SystemExit(
            "prepare_wolstrng: the live arm repeats a name; the shipped table "
            "does not")

    declared = DECL.findall(header)
    if len(declared) != ENTRIES:
        raise SystemExit(
            "prepare_wolstrng: the header declares %d names, the shipped table "
            "defines %d" % (len(declared), ENTRIES))
    if set(declared) != set(names):
        only_decl = sorted(set(declared) - set(names))
        only_def = sorted(set(names) - set(declared))
        raise SystemExit(
            "prepare_wolstrng: the header and the table disagree: %r declared "
            "only, %r defined only" % (only_decl, only_def))

    # The closure is empty. Strip the comments, the literals and the entry
    # names, and what is left in the live arm must be `const char`, the array
    # spelling, the pragma and the preprocessor line that opened it. Any other
    # identifier is a dependency the stub would have to supply.
    arm = english_arm(source)
    arm = re.sub(r"//[^\n]*", "", arm)
    arm = re.sub(r"/\*.*?\*/", "", arm, flags=re.S)
    arm = re.sub(r'"(?:\\.|[^"\\])*"', '""', arm)
    arm = re.sub(r"\bTXT_WOL_[A-Z0-9_]+\b", "", arm)
    arm = re.sub(r"#.*", "", arm)
    leftovers = set(re.findall(r"[A-Za-z_]\w*", arm)) - {"const", "char"}
    if leftovers:
        raise SystemExit(
            "prepare_wolstrng: the live arm reaches identifiers the measured "
            "closure does not carry: %s" % sorted(leftovers))

    after = compile_errors(root)
    if after:
        raise SystemExit(
            "prepare_wolstrng: %d errors remain after the pre-pass" % after)
    print("prepare_wolstrng: %d live entries, the header declares the same %d, "
          "the live arm reaches no external name, %d errors"
          % (ENTRIES, len(declared), after))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
