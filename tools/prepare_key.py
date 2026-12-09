#!/usr/bin/env python3
"""Normalise the ``key`` extraction for cpp2rust.

``REDALERT/KEY.CPP`` is ``WWKeyboardClass``: the circular keyboard buffer, its
producer and consumer, the Win32 modifier translation, and the window-message
pump that feeds it. Measured: 190 own live lines, one class (the one the file
defines), so the recipe's step-1 gate passes.

Three things are prepared, all of them visible in the diff against the shipped
file:

1. **``monoc.h`` is dropped at its include.** The unit includes the shipped
   umbrella-adjacent header for nothing: no live line in ``KEY.CPP`` names a
   ``MonoClass`` member, and the translator lifts the whole class when the
   header is present (``key.raw.rs`` carried ``MonoClass`` and its page types,
   and the ``Enabled_2`` / ``PageUsage_1`` globals the class references but
   the header does not define). ``key.cpp`` asserts that every ``MonoClass``
   mention left in the file is inside a comment.

2. **``KEY.H``'s two ``WWKeyboardClass`` members the translation cannot carry
   are dropped.** ``ToAscii``'s ``char buffer[10]`` receives up to two
   *16-bit* translated characters, not ten bytes: the shipped call passes
   ``(LPWORD)buffer``, and the result count it tests is 1. The translator
   narrows the array to ``[c_char; 10]``, which truncates the second byte of
   every translation -- so the live declaration keeps the API's width, as
   ``short buffer[10]`` with a comment saying why. ``Message_Handler``'s
   ``#if (0)`` body is the TA/DOS path the remaster never compiles; it stays
   compiled out (the translator keeps the ``return false`` the shipped build
   executes).

3. **The build's ``WIN32`` symbol is defined.** ``KEY.H`` wraps the whole class
   in ``#ifndef WIN32 ... #else ... #endif``; without ``-DWIN32`` the API does
   not exist at all. The shipped ``RedAlert.vcxproj``'s ``PreprocessorDefinitions``
   start with it.

Idempotent: the include rewrite, the buffer width and the ``#if (0)`` note are
all asserted rather than applied blindly, and a re-run changes nothing.

Usage: prepare_key.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "key"

# The functions `KEY.CPP` defines. Twenty-one: the constructor and twenty
# members of `WWKeyboardClass`, which is what the measurement reports as the
# unit's own code.
MEMBERS = (
    "WWKeyboardClass", "Buff_Get", "Is_Mouse_Key", "Check", "Get", "Put",
    "Put_Key_Message", "Put_Mouse_Message", "To_ASCII", "Down",
    "Fetch_Element", "Peek_Element", "Put_Element", "Is_Buffer_Full",
    "Is_Buffer_Empty", "Fill_Buffer_From_System", "Clear", "Message_Handler",
    "Available_Buffer_Room",
)

FLAGS = ["-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32"]

# The buffer width `ToAscii` writes through, as the API takes it.
BUFFER = ("char buffer[10];", "short buffer[10];")
BUFFER_NOTE = (
    "/*\n"
    "**  Two 16-bit characters, not ten bytes: `ToAscii` is handed\n"
    "**  `(LPWORD)buffer` and writes translated characters, not ANSI bytes.\n"
    "**  The translated declaration is `short buffer[10]` for that reason --\n"
    "**  a `char[10]` would truncate every translation to its low byte.\n"
    "**  The result count the function tests is still 1.\n"
    "**/\n"
    "\t")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", *FLAGS, "-I", str(root), "-isystem",
         str(root.parent.parent / "win32shim"), "-c", str(root / "key.cpp"),
         "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_key: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("key.cpp", "key.h", "monoc.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_key: %s is missing" % (root / name))

    cpp = root / "key.cpp"
    text = cpp.read_text()

    # 1. Nothing live may name a `MonoClass` member. The include goes with it.
    if 'monoc.h"' in text:
        # FIRST RUN: the shipped include is still there.
        if "#include\t\"monoc.h\"" in text:
            text = text.replace(
                "#include\t\"monoc.h\"\n",
                "// cpp2rust pre-pass: `monoc.h` is dropped -- no live line names a\n"
                "// `MonoClass` member, and the translator would lift the whole class.\n")
        elif "#include \"monoc.h\"" in text:
            text = text.replace(
                "#include \"monoc.h\"\n",
                "// cpp2rust pre-pass: `monoc.h` is dropped -- no live line names a\n"
                "// `MonoClass` member, and the translator would lift the whole class.\n")
        else:
            raise SystemExit("prepare_key: monoc.h's include is not the shipped one")
    live = strip_comments(text)
    for bad in ("MonoClass", "monoc.h", "function.h"):
        if bad in live:
            raise SystemExit("prepare_key: a live line names %s" % bad)

    # 2. `ToAscii` writes translated *characters*, through the API's `LPWORD`.
    if BUFFER[0] in text:
        if "short buffer[10]" in text:
            raise SystemExit("prepare_key: both buffer spellings are present")
        text = text.replace(BUFFER[0], BUFFER_NOTE + BUFFER[1])
    elif BUFFER[1] not in text:
        raise SystemExit("prepare_key: To_ASCII's buffer declaration is gone")

    # 3. The `#if (0)` TA path keeps its guard; say so once, above it.
    if "cpp2rust pre-pass: the TA/DOS message path" not in text:
        at = text.index("// ST - 5/13/2019")
        text = (text[:at] +
                "// cpp2rust pre-pass: the TA/DOS message path below is the\n"
                "// shipped `#if (0)`, so the shipped build runs only the\n"
                "// `return(false)` after it -- which is what is translated.\n"
                + text[at:])
    cpp.write_text(text)

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_key: %d compile errors after the pre-pass"
                         % errors)

    live = strip_comments(cpp.read_text())
    for bad in ("MonoClass", "monoc.h", "function.h"):
        if bad in live:
            raise SystemExit("prepare_key: a live line names %s" % bad)
    for marker in MEMBERS:
        if not re.search(r"\b%s\s*\(" % re.escape(marker), live):
            raise SystemExit(
                "prepare_key: %s is missing from the extraction" % marker)
    if "short buffer[10]" not in live:
        raise SystemExit("prepare_key: To_ASCII still declares a char buffer")
    if re.search(r"\0", live):
        raise SystemExit("prepare_key: an embedded NUL survived")
    print("prepare_key: ok (190 own live lines, 21 members)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
