#!/usr/bin/env python3
"""Normalise the ``audio_td`` extraction for cpp2rust.

``TIBERIANDAWN/AUDIO.CPP`` is 266 own live lines: the two ``Sound_Effect``
overloads, ``Speak``, ``Speak_AI``, ``Stop_Speaking``, ``Is_Speaking``, the two
big lookup tables, and the Win32 audio stand-ins at the top of the file. It
includes ``function.h``, the umbrella that pulls in the whole object model.

The closure is ``audiostreamstub.h``: ``HouseClass`` (only a forwarded
pointer), ``MixFileClass::Retrieve`` (a recorder), the sound globals
(``Special``, ``Options``, ``SoundOn``, ``SampleType``, ``SpeakQueue``,
``SpeechBuffer``), the remaster's ``On_Sound_Effect``/``On_Speech``/``On_Ping``
intercepts, the Win32 prototypes the unit defines, and the shipped helpers
(``_makepath``, ``Fixed_To_Cardinal``, ``MIN``/``ABS``). The unit's own
``audio.h`` declares ``AudioClass``, which this module never uses; it ships
beside the extraction but is not compiled.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``audiostreamstub.h``.
2. Pins Win32 ``long`` to 32 bits.
3. Asserts the extraction compiles with 0 errors and that every member and
   both tables survived.

Usage: prepare_audio_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "audio_td"

MEMBERS = (
    "Sound_Effect",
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


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root):
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "audio.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_audio_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "audio.cpp"
    text = cpp.read_text()
    text = text.replace('#include\t"function.h"', '#include "audiostreamstub.h"')
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    cpp.write_text(text)

    body = strip_comments(text)
    if re.search(r'#include\s+"function\.h"', body):
        raise SystemExit("prepare_audio_td: the umbrella include survived")
    if re.search(r"\blong\b", body):
        raise SystemExit("prepare_audio_td: an unpinned `long` survived")
    for member in MEMBERS:
        if member not in text:
            raise SystemExit("prepare_audio_td: %s did not survive" % member)
    for table in ("SoundEffectName[VOC_COUNT]", "Speech[VOX_COUNT]"):
        if table not in text:
            raise SystemExit("prepare_audio_td: the table %s did not survive" % table)

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_audio_td: the extraction still has %d compile "
                         "errors" % errors)
    print("prepare_audio_td: umbrella routed at the stub, `long` pinned, "
          "0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
