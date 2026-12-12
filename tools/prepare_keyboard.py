#!/usr/bin/env python3
"""Normalise the ``keyboard`` extraction for cpp2rust.

``REDALERT/KEYBOARD.CPP`` is ``WWKeyboardClass``: the twin of ``KEY.CPP``
(``cnc_key``), differing in the simple ``Clear``, the live ``void``
``Message_Handler``, the ``_Kbd`` global, and the absence of
``Put_Mouse_Message`` / ``Available_Buffer_Room``. The extraction in
``cpp/extracted/keyboard`` is the vendor file verbatim apart from the two
pre-pass rewrites below (asserted against
``CnC_Remastered_Collection/REDALERT/KEYBOARD.CPP`` / ``KEYBOARD.H``):

1. **``monoc.h`` is dropped at its include.** No live line in
   ``KEYBOARD.CPP`` names a ``MonoClass`` member, and the translator lifts
   the whole class when the header is present.
2. **``To_ASCII``'s buffer keeps the API's ``WORD`` width.** ``ToAscii``
   writes *characters*, not bytes -- the shipped call casts
   ``char buffer[10]`` to ``(LPWORD)`` -- so the live declaration is
   ``short buffer[10]``, as in ``prepare_key.py``.

Idempotent: the rewrites are asserted rather than applied blindly, and a
re-run changes nothing. Usage: prepare_keyboard.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "keyboard"

MEMBERS = (
    "WWKeyboardClass", "Buff_Get", "Is_Mouse_Key", "Check", "Get", "Put",
    "Put_Key_Message", "To_ASCII", "Down", "Fetch_Element", "Peek_Element",
    "Put_Element", "Is_Buffer_Full", "Is_Buffer_Empty",
    "Fill_Buffer_From_System", "Clear", "Message_Handler",
)

FLAGS = ["-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32"]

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

MONOC_NOTE = ("// cpp2rust pre-pass: `monoc.h` is dropped -- no live line names a\n"
              "// `MonoClass` member, and the translator would lift the whole class.\n")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def transform(text: str) -> str:
    if 'monoc.h"' in text:
        if "#include\t\"monoc.h\"\n" in text:
            text = text.replace("#include\t\"monoc.h\"\n", MONOC_NOTE)
        elif "#include \"monoc.h\"\n" in text:
            text = text.replace("#include \"monoc.h\"\n", MONOC_NOTE)
        else:
            raise SystemExit("prepare_keyboard: monoc.h's include is not the shipped one")
    if BUFFER[0] in text:
        if "short buffer[10]" in text:
            raise SystemExit("prepare_keyboard: both buffer spellings are present")
        text = text.replace(BUFFER[0], BUFFER_NOTE + BUFFER[1])
    elif BUFFER[1] not in text:
        raise SystemExit("prepare_keyboard: To_ASCII's buffer declaration is gone")
    return text


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", *FLAGS, "-I", str(root), "-isystem",
         str(REPO / "cpp/win32shim"), "-c", str(root / "keyboard.cpp"),
         "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=180)
    return out.stderr.count("error:")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_keyboard: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("keyboard.cpp", "keyboard.h", "monoc.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_keyboard: %s is missing" % (root / name))

    cpp = root / "keyboard.cpp"
    text = transform(cpp.read_text())
    cpp.write_text(text)

    vendor = REPO / "CnC_Remastered_Collection/REDALERT"
    if transform((vendor / "KEYBOARD.CPP").read_text()) != text:
        raise SystemExit("prepare_keyboard: extraction is not vendor KEYBOARD.CPP "
                         "modulo the monoc.h routing and buffer width")
    if not ws_eq((vendor / "KEYBOARD.H").read_bytes(), (root / "keyboard.h").read_bytes()):
        raise SystemExit("prepare_keyboard: keyboard.h is not vendor KEYBOARD.H verbatim")

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_keyboard: %d compile errors after the pre-pass" % errors)

    live = strip_comments(cpp.read_text())
    for bad in ("MonoClass", "monoc.h", "function.h"):
        if bad in live:
            raise SystemExit("prepare_keyboard: a live line names %s" % bad)
    for marker in MEMBERS:
        if not re.search(r"\b%s\s*\(" % re.escape(marker), live):
            raise SystemExit("prepare_keyboard: %s is missing from the extraction" % marker)
    if "short buffer[10]" not in live:
        raise SystemExit("prepare_keyboard: To_ASCII still declares a char buffer")
    if "Put_Mouse_Message" in live or "Available_Buffer_Room" in live:
        raise SystemExit("prepare_keyboard: KEY.CPP-only members leaked into KEYBOARD.CPP")
    if re.search(r"\0", live):
        raise SystemExit("prepare_keyboard: an embedded NUL survived")
    print("prepare_keyboard: ok (vendor verbatim modulo monoc routing + buffer width, 17 members)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
