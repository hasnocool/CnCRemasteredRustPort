#!/usr/bin/env python3
"""Normalise the ``drawmisc_w32_td`` extraction (TIBERIANDAWN/WIN32LIB/DrawMisc.cpp).

STATUS: WALL (lane H4, see .omo/evidence/lane-h4-drawmisc.md). The routing
and stub surface below are complete -- preprocessing passes and every
remaining compile error sits inside an MSVC ``__asm`` block -- but the 21
``__asm`` blocks (3,521 lines, the bodies of Buffer_Draw_Line through
Buffer_Get_Pixel; LCW_Uncompress is live here, #if 0 in the RA twin)
are NOT re-spelled: they are whole pixel routines with
indirect calls through a label-address table (Buffer_Draw_Line), a
register-convention call chain (Apply_XOR_Delta_To_Page_Or_Viewport ->
XOR/Copy_Delta_Buffer), adc/shld fixed-point inner loops and idiv faults
(Linear_Scale_To_Linear). A faithful re-spelling plus a GNU-assembly
verification harness over viewport/icon buffers is the remaining work;
this script pins the extraction so that lane starts from asserted ground.

Transforms (each asserted), extraction otherwise verbatim vs pristine:
1. Routing: ``#include "gbuffer.h"`` + ``#include "MISC.H"`` ->
   ``#include "drawmisc.h"``. (TD has no WSA.H include; the RA twin's
   contributes no live symbol.)
2. Apostrophe fix: ``it's`` -> ``it is`` (4 occurrences, lines 1143/1155,
   inside asm comments). Shipped spelling fails preprocessing:
   ``1143:49: error: invalid suffix on literal`` (RA twin: 1144:49). Spacing alone
   (``it 's``) still fails -- the two apostrophes tokenise as one
   character literal with an identifier suffix -- so the apostrophe is
   dropped. Comment-only deviation; no code line changes.

Checks: byte-equal to the transform of pristine; all 21 members present;
21 __asm blocks survive; clang -E passes; stub TU compiles; compile
errors of drawmisc.cpp are all inside __asm blocks (census printed).

Usage: prepare_drawmisc_w32_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "drawmisc_w32_td"
PRISTINE = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "WIN32LIB" / "DrawMisc.cpp"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")

MEMBERS = ("Buffer_Draw_Line", "Buffer_Fill_Rect", "Buffer_Clear",
           "Linear_Blit_To_Linear", "Linear_Scale_To_Linear", "Init_Stamps",
           "Buffer_Draw_Stamp", "Buffer_Draw_Stamp_Clip", "Buffer_Remap",
           "Apply_XOR_Delta", "Apply_XOR_Delta_To_Page_Or_Viewport",
           "XOR_Delta_Buffer", "Copy_Delta_Buffer", "Build_Fading_Table",
           "Set_Palette_Range", "Bump_Color", "Buffer_Put_Pixel",
           "Clip_Rect", "Confine_Rect", "LCW_Uncompress", "Buffer_To_Page",
           "Buffer_Get_Pixel")


def find_asm_blocks(text):
    """Line spans of every `__asm { ... }` block, brace-matched."""
    lines = text.splitlines()
    spans = []
    i = 0
    while i < len(lines):
        if "__asm" in lines[i]:
            start = i + 1
            j = i
            while "{" not in lines[j]:
                j += 1
            depth = lines[j].count("{")
            j += 1
            while depth > 0:
                depth += lines[j].count("{") - lines[j].count("}")
                j += 1
            spans.append((start, j))
            i = j
        else:
            i += 1
    return spans


def transform(text):
    old = '#include "gbuffer.h"\n#include "MISC.H"\n'
    assert text.count(old) == 1, "routing includes not found"
    text = text.replace(old, '#include "drawmisc.h"\n', 1)
    n = text.count("it's")
    assert n == 4, "expected 4 apostrophes to fix, found %d" % n
    text = text.replace("it's", "it is")
    return text


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_drawmisc_w32_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("drawmisc.h", "drawmiscstub.h", "drawmiscstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_drawmisc_w32_td: %s is missing" % (root / name))
    expected = transform(PRISTINE.read_text())
    dest = root / "drawmisc.cpp"
    dest.write_text(expected)
    text = dest.read_text()
    assert text == expected, "extraction is not the transform of pristine"
    assert '#include "drawmisc.h"' in text, "routing missing"
    assert '"gbuffer.h"' not in text and '"MISC.H"' not in text, \
        "original headers survive"
    for m in MEMBERS:
        assert m in text, "member missing: %s" % m
    spans = find_asm_blocks(text)
    assert len(spans) == 21, "expected 21 __asm blocks, found %d" % len(spans)

    pp = subprocess.run(
        list(CLANG) + ["-E", "-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       str(dest), "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=300)
    assert pp.returncode == 0, "preprocess failed:\n%s" % pp.stderr[:2000]

    stub = subprocess.run(
        list(CLANG) + ["-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-c", str(root / "drawmiscstub.cpp"), "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=300)
    assert stub.returncode == 0, "drawmiscstub.cpp failed:\n%s" % stub.stderr[:2000]

    cc = subprocess.run(
        list(CLANG) + ["-ferror-limit=0", "-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-c", str(dest), "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=300)
    err_lines = [int(m.group(1)) for m in
                 (re.search(r"drawmisc\.cpp:(\d+):\d+: error:", l)
                  for l in cc.stderr.splitlines()) if m]
    outside = [n for n in err_lines
               if not any(s <= n <= e for s, e in spans)]
    assert not outside, "compile errors outside __asm blocks: %s" % outside[:10]
    print("prepare_drawmisc_w32_td: WALL -- extraction asserted verbatim-except-"
          "routing+apostrophe; preprocess ok; stub compiles; %d compile "
          "errors, all inside the 21 __asm blocks (0 outside)"
          % len(err_lines))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
