#!/usr/bin/env python3
"""Normalise the ``audio`` extraction for cpp2rust.

``REDALERT/AUDIO.CPP`` is 363 own live lines: the two ``Sound_Effect``
overloads, ``Voc_From_Name``, ``Voc_Name``, ``Speech_Name``, ``Speak``,
``Speak_AI``, ``Stop_Speaking``, ``Is_Speaking``, the two big lookup tables,
and the Win32 audio stand-ins at the top of the file. It includes
``function.h``, the umbrella that pulls in the whole object model.

The closure is ``audiostreamstub.h``: ``HouseClass`` (only a forwarded
pointer), the sound globals (``Special``, ``Options``, ``SoundOn``,
``Debug_Quiet``, ``SampleType``, ``SpeakQueue``, ``SpeechBuffer``), the
remaster's ``On_Sound_Effect``/``On_Speech``/``On_Ping`` intercepts, the Win32
prototypes the unit defines, and the shipped helpers. The unit's own
``audio.h`` declares ``AudioClass``, which this module never uses; it ships
beside the extraction but is not compiled.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``audiostreamstub.h``.
2. Pins Win32 ``long`` to 32 bits.
3. Asserts the extraction compiles with 0 errors, that every member and both
   tables survived, and that the closure's ``VOC_COUNT``/``VOX_COUNT`` are the
   shipped 166/116.

Usage: prepare_audio.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "audio"

MEMBERS = (
    "Sound_Effect",
    "Voc_From_Name",
    "Voc_Name",
    "Speech_Name",
    "Speak",
    "Speak_AI",
    "Stop_Speaking",
    "Is_Speaking",
    "File_Stream_Sample",
    "Play_Sample",
    "Set_Sound_Vol",
    "Stop_Primary_Sound_Buffer",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

PROBE = """
#include "audiostreamstub.h"
static_assert(VOC_COUNT == 166, "VOC_COUNT");
static_assert(VOX_COUNT == 116, "VOX_COUNT");
int main() { return 0; }
"""


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root, source):
    out = subprocess.run(
        list(CLANG) + ["-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-c", str(root / source), "-o", str(root / (source + ".o"))],
        capture_output=True, text=True, errors="replace")
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def probe_errors(root):
    probe = root / "_prepare_probe.cpp"
    probe.write_text(PROBE)
    try:
        out = subprocess.run(
            list(CLANG) + ["-I", str(root), "-fsyntax-only", str(probe)],
            capture_output=True, text=True, errors="replace")
        if out.returncode != 0:
            sys.stderr.write(out.stderr)
        return sum(1 for line in out.stderr.splitlines() if ": error:" in line)
    finally:
        probe.unlink(missing_ok=True)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_audio: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "audio.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include\s+"function\.h"', '#include "audiostreamstub.h"', text)
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    # clang rejects MSVC's `voc++` on an enum; the cast is equivalent.
    text = text.replace(
        "for (VocType voc = VOC_FIRST; voc < VOC_COUNT; voc++) {",
        "for (VocType voc = VOC_FIRST; voc < VOC_COUNT; voc = (VocType)(voc + 1)) {")
    cpp.write_text(text)

    body = strip_comments(text)
    if re.search(r'#include\s+"function\.h"', body):
        raise SystemExit("prepare_audio: the umbrella include survived")
    if re.search(r"\blong\b", body):
        raise SystemExit("prepare_audio: an unpinned `long` survived")
    if "voc < VOC_COUNT; voc++)" in body:
        raise SystemExit("prepare_audio: the From_Name increment survived")
    for member in MEMBERS:
        if member not in text:
            raise SystemExit("prepare_audio: %s did not survive" % member)
    for table in ("SoundEffectName[VOC_COUNT]", "Speech[VOX_COUNT]"):
        if table not in text:
            raise SystemExit("prepare_audio: the table %s did not survive" % table)

    errors = compile_errors(root, "audio.cpp") + \
        compile_errors(root, "audiostreamstub.cpp") + probe_errors(root)
    for leftover in ("audio.cpp.o", "audiostreamstub.cpp.o"):
        (root / leftover).unlink(missing_ok=True)
    if errors:
        raise SystemExit("prepare_audio: the extraction still has %d compile "
                         "errors" % errors)
    print("prepare_audio: umbrella routed at the stub, `long` pinned, "
          "166/116 table entries, 0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
