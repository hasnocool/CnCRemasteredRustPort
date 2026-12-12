#!/usr/bin/env python3
"""Normalise the ``msglist_td`` extraction for cpp2rust.

``TIBERIANDAWN/MSGLIST.CPP`` is 358 own live lines: the message list, its
constructor/destructor/`Init`, the duplicate and multi-segment merge in
`Add_Message`, the edit line, the timeout sweep in `Manage`, the key handling in
`Input`, `Draw`, `Num_Messages` and `Set_Width`. It includes ``function.h``.

The closure is ``msgliststub.h``/``msgliststub.cpp``: `GadgetClass` with the
shipped `LinkClass` list folded in, `TextLabelClass`, `TimerClass`/`TickCount`,
`Keyboard::To_ASCII`, the two renderers and `String_Pixel_Width`, the mouse
hide/show pair, and the `DEFINES.H` message constants and key values. The
display calls are recorders, so the harness compares what was printed.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at the stub, and restores the
   ``#include "msglist.h"`` the umbrella used to supply.
2. Inserts the stub include after the header's guard.
3. Pins Win32 ``long`` to 32 bits.
4. Asserts the extraction compiles with 0 errors and every member survived.

Usage: prepare_msglist_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "msglist_td"

MEMBERS = (
    "MessageListClass::MessageListClass",
    "MessageListClass::~MessageListClass",
    "MessageListClass::Init",
    "MessageListClass::Add_Message",
    "MessageListClass::Add_Edit",
    "MessageListClass::Get_Edit_Buf",
    "MessageListClass::Manage",
    "MessageListClass::Input",
    "MessageListClass::Draw",
    "MessageListClass::Num_Messages",
    "MessageListClass::Set_Width",
    "MessageBuffers",
    "BufferAvail",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root):
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "msglist.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


HOIST_ONLY_PAIRS = [
    ("TextLabelClass", "GadgetClass"),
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
        print("prepare_msglist_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "msglist.cpp"
    text = cpp.read_text()
    text = text.replace('#include "function.h"',
                        '#include "msgliststub.h"\n#include "msglist.h"')
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    cpp.write_text(text)

    header = root / "msglist.h"
    htext = header.read_text()
    guard = "#ifndef MSGLIST_H\n#define MSGLIST_H"
    if guard in htext and '#include "msgliststub.h"' not in htext:
        htext = htext.replace(guard, guard + '\n\n#include "msgliststub.h"', 1)
    htext = re.sub(r"\bunsigned long\b", "uint32_t", htext)
    htext = re.sub(r"\blong\b", "int32_t", htext)
    header.write_text(htext)

    for name in ("msglist.cpp", "msglist.h", "msgliststub.h", "msgliststub.cpp"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "gadget.h", "txtlabel.h", "link.h"):
            if re.search(r'#include\s+"%s"' % re.escape(bad), body):
                raise SystemExit("prepare_msglist_td: %s still includes %s"
                                 % (name, bad))
        if name in ("msglist.cpp", "msglist.h") and re.search(r"\blong\b", body):
            raise SystemExit("prepare_msglist_td: %s still has an unpinned `long`"
                             % name)

    for member in MEMBERS:
        if member not in cpp.read_text():
            raise SystemExit("prepare_msglist_td: %s did not survive" % member)
    for marker in ("class MessageListClass", "TextLabelClass * MessageList;",
                   "MessageX;", "Width;",
                   "char MessageBuffers[MAX_NUM_MESSAGES][MAX_MESSAGE_LENGTH + 30];"):
        if marker not in header.read_text():
            raise SystemExit("prepare_msglist_td: %r is missing from the header"
                             % marker)

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_msglist_td: the extraction still has %d compile "
                         "errors" % errors)
    write_hierarchy(root)
    print("prepare_msglist_td: umbrella routed at the stub, `long` pinned, "
          "0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
