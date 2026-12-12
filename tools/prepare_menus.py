#!/usr/bin/env python3
"""Normalise the ``menus`` extraction for cpp2rust.

``REDALERT/MENUS.CPP`` is the Red Alert menu system: the entry/selection
helpers, ``Setup_Menu``/``Check_Menu``/``Do_Menu`` and ``Main_Menu``. It
includes ``function.h``, the umbrella that pulls in the whole object model,
and (under the shipped ``WIN32`` define) ``ccdde.h``.

The pre-pass routes ``function.h`` at ``menusstub.h`` -- the de-virtualised
gadget hierarchy plus the menu tables, the window layer and the scripted
keyboard -- and leaves the ``WIN32`` branches live, because the shipped
translation is the Windows build (`RESFACTOR` 2, the keyboard mask that keeps
the ``WWKEY_VK_BIT``). The extraction keeps the module's source otherwise
untouched: the stub answers every name the live lines reach.

What it does, idempotently:

1. routes ``function.h`` at ``menusstub.h``;
2. asserts the extraction compiles with **0 errors** under the shipped
   ``REDALERT`` defines, and that the unit's seven definitions survived;
3. asserts no umbrella include remains.

Usage: prepare_menus.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "menus"

MEMBERS = (
    "Select_To_Entry",
    "Flash_Line",
    "Coordinates_In_Region",
    "Setup_Menu",
    "Check_Menu",
    "Do_Menu",
    "Main_Menu",
)

DEFINES = ("TRUE_FALSE_DEFINED", "ENGLISH", "WIN32", "NDEBUG", "_WINDOWS",
           "_USRDLL", "REDALERT_EXPORTS")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root):
    args = list(CLANG) + ["-D%s" % d for d in DEFINES] + [
        "-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
        "-fsyntax-only", str(root / "menus.cpp"),
    ]
    out = subprocess.run(args, capture_output=True, text=True)
    return out.stderr


HOIST_ONLY_PAIRS = [
    ("ControlClass", "GadgetClass"),
    ("ToggleClass", "ControlClass"),
    ("TextButtonClass", "ToggleClass"),
]

def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        h.name: h.read_text(errors="replace")
        for h in sorted(root.glob("*.h"))
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_menus: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "menus.cpp"
    text = cpp.read_text()
    text = text.replace('#include "function.h"', '#include "menusstub.h"')
    cpp.write_text(text)

    body = strip_comments(text)
    if re.search(r'#include\s+"function\.h"', body):
        raise SystemExit("prepare_menus: the umbrella include survived")
    for member in MEMBERS:
        if member not in text:
            raise SystemExit("prepare_menus: %s did not survive" % member)

    stderr = compile_errors(root)
    errors = sum(1 for line in stderr.splitlines() if ": error:" in line)
    if errors:
        sys.stderr.write(stderr)
        raise SystemExit("prepare_menus: the extraction still has %d compile "
                         "errors" % errors)

    write_hierarchy(root)
    print("prepare_menus: function.h routed at menusstub.h, shipped WIN32 "
          "branches live, 0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
