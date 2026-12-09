#!/usr/bin/env python3
"""Normalise the ``jshell_td`` extraction for cpp2rust.

``TIBERIANDAWN/JSHELL.CPP`` includes ``function.h`` (the umbrella that pulls in
the whole object model) and ``wwfile.h`` (the pure-virtual file interface).
Measured with ``tools/measure_units.py --defines shipped``: 137 own live lines
and the ``*Class`` set ``['FileClass']``, which is only a reference parameter
here. It is de-virtualised in ``jshellstub.h``.

This pass:

* routes ``#include "function.h"``/``"wwfile.h"`` at the module's own
  ``jshell.h`` (which includes ``jshellstub.h``);
* pins the Win32 ``long``/``unsigned long`` to ``int32_t``/``uint32_t`` in the
  extraction, skipping comment lines (the shipped unit is 32-bit);
* compiles ``jshell.cpp`` and ``jshellstub.cpp`` with the exact flags the regen
  ``compile_commands.json`` uses and asserts 0 errors;
* asserts all eight functions survive and that the source and stub reach the
  same closure words.

Idempotent: every rewrite guards its post state. Usage:
prepare_jshell_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "jshell_td"

# The shipped functions.
MEMBERS = (
    "Small_Icon",
    "Set_Window",
    "Fatal",
    "Load_Uncompress",
    "Load_Alloc_Data",
    "Translucent_Table_Size",
    "Build_Translucent_Table",
    "Conquer_Build_Translucent_Table",
)

# The closure names the source reaches (the stub must carry all of them plus
# the constants only the seam implementation uses).
CLOSURE_SOURCE = (
    "IControl_Type",
    "WindowList",
    "WINDOWX",
    "WINDOWY",
    "WINDOWWIDTH",
    "WINDOWHEIGHT",
    "CompHeaderType",
    "TLucentType",
    "BuffType",
    "FileClass",
    "Add_Long_To_Pointer",
    "Mem_Copy",
    "Uncompress_Data",
    "Build_Fading_Table",
    "Conquer_Build_Fading_Table",
    "Prog_End",
    "Mono_Printf",
    "GlyphX_Debug_Print",
    "RunningAsDLL",
    "SEEK_CUR",
)

CLOSURE_STUB = CLOSURE_SOURCE + (
    "BufferClass",
    "WINDOWFCOL",
    "WINDOWBCOL",
    "WINDOWCURSORX",
    "WINDOWCURSORY",
    "NOCOMPRESS",
    "LCW",
    "SEEK_SET",
    "SEEK_END",
)

# ``long``-bearing spellings the source must not carry after the pin. The
# comment lines are skipped, so the prose "9 bytes long" is not a violation.
LONG_WORDS = (
    r"(?<![A-Za-z0-9_])unsigned\s+long(?![A-Za-z0-9_])",
    r"(?<![A-Za-z0-9_])long(?![A-Za-z0-9_])",
)


def strip_comment_lines(text: str) -> str:
    kept = []
    for line in text.splitlines():
        stripped = line.lstrip()
        if stripped.startswith(("*", "//", "/*")):
            kept.append("")
        else:
            kept.append(line)
    return "\n".join(kept)


def compile_errors(root: Path, source: str) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-c", str(root / source), "-o", str(root / (source + ".o"))],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        sys.stderr.write(out.stderr)
    return out.stderr.count("error:")


def pin_widths(path: Path) -> bool:
    text = path.read_text()
    changed = False
    out = []
    for line in text.splitlines(True):
        stripped = line.lstrip()
        if stripped.startswith(("*", "//", "/*")):
            out.append(line)
            continue
        new = re.sub(LONG_WORDS[0], "uint32_t", line)
        new = re.sub(LONG_WORDS[1], "int32_t", new)
        if new != line:
            changed = True
        out.append(new)
    if changed:
        path.write_text("".join(out))
    return changed


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    for name in ("jshell.cpp", "jshell.h", "jshellstub.h", "jshellstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_jshell_td: missing %s" % name)

    source = (root / "jshell.cpp").read_text()

    # --- the umbrella is gone; the module header reaches the closure ------
    routed = '#include\t"jshell.h"'
    if routed not in source:
        source = source.replace(
            '#include\t"function.h"\n#include\t"wwfile.h"', routed)
        (root / "jshell.cpp").write_text(source)
    source = (root / "jshell.cpp").read_text()
    if "function.h" in source or "wwfile.h" in source:
        raise SystemExit("prepare_jshell_td: an umbrella include survived")
    if '#include "jshellstub.h"' not in (root / "jshell.h").read_text():
        raise SystemExit("prepare_jshell_td: jshell.h does not reach the stub")

    # --- the Win32 widths are pinned --------------------------------------
    pin_widths(root / "jshell.cpp")
    code = strip_comment_lines((root / "jshell.cpp").read_text())
    for pattern in LONG_WORDS:
        if re.search(pattern, code):
            raise SystemExit(
                "prepare_jshell_td: a bare Win32 `long` survived the pin: %r"
                % re.search(pattern, code).group(0))
    for spelling in ("int32_t Load_Uncompress(", "int32_t Translucent_Table_Size(",
                     "int32_t size = file.Size();", "return((int32_t)size);"):
        if spelling not in (root / "jshell.cpp").read_text():
            raise SystemExit(
                "prepare_jshell_td: the pinned width %r is missing" % spelling)

    # --- compile ----------------------------------------------------------
    errors = compile_errors(root, "jshell.cpp") + compile_errors(root, "jshellstub.cpp")
    for leftover in ("jshell.cpp.o", "jshellstub.cpp.o"):
        (root / leftover).unlink(missing_ok=True)
    if errors != 0:
        raise SystemExit("prepare_jshell_td: %d compile errors in the extraction"
                         % errors)

    # --- every function and closure word survives -------------------------
    code = strip_comment_lines((root / "jshell.cpp").read_text())
    stub = strip_comment_lines((root / "jshellstub.h").read_text())
    for name in MEMBERS:
        if not re.search(r"\b%s\b" % re.escape(name), code):
            raise SystemExit("prepare_jshell_td: function %s is missing" % name)
    for name in CLOSURE_SOURCE:
        if not re.search(r"\b%s\b" % re.escape(name), code):
            raise SystemExit(
                "prepare_jshell_td: the source no longer reaches %s" % name)
    for name in CLOSURE_STUB:
        if not re.search(r"\b%s\b" % re.escape(name), stub):
            raise SystemExit(
                "prepare_jshell_td: the stub does not carry %s" % name)

    print("prepare_jshell_td: function.h routed at jshell.h; 0 errors, "
          "%d functions, %d closure names verified"
          % (len(MEMBERS), len(CLOSURE_STUB)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
