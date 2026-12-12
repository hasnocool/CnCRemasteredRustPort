#!/usr/bin/env python3
"""Normalise the ``msglist`` extraction for cpp2rust.

``REDALERT/MSGLIST.CPP`` is the multiplayer message list: the constructor,
destructor, ``Init``, ``Reset``, the duplicate and multi-segment merge in
``Add_Message`` (the shipped body is mostly ``#if (0)``; the live tail calls
the remastered ``On_Message`` hook), ``Get_Message``/``Get_Label``,
``Concat_Message``, the edit line (``Add_Edit``/``Remove_Edit``/
``Get_Edit_Buf``/``Set_Edit_Color``), the timeout sweep in ``Manage``, the key
handling in ``Input``, ``Draw``, ``Num_Messages``, ``Set_Width``,
``Trim_Message`` and ``Compute_Y``. It includes ``function.h``.

The closure is ``msgliststub.h``/``msgliststub.cpp``: ``GadgetClass`` with the
shipped ``LinkClass`` list folded in, ``TextLabelClass``, the ``TickCount``
conversion, ``Keyboard->To_ASCII``, the ``ColorRemaps`` table, the renderers
and ``String_Pixel_Width``, the mouse hide/show pair, ``On_Message``, and the
``DEFINES.H`` colour/key/tick constants. The display calls are recorders, so
the harness compares what was printed.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at the stub, and restores the
   ``#include "msglist.h"`` the umbrella used to supply.
2. Inserts the stub include after the header's guard.
3. Pins Win32 ``unsigned long`` to 32 bits (``UserData1``/``UserData2`` and
   the timer conversion), leaving the 64-bit ``long long`` message id alone.
4. Replaces the three one-bit flags with plain 32-bit fields; cpp2rust emits
   full-width fields for bitfields and reverses their order, which would
   corrupt the class layout.
5. Asserts the extraction compiles with 0 errors and every member survived.

Usage: prepare_msglist.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "msglist"

MEMBERS = (
    "MessageListClass::MessageListClass",
    "MessageListClass::~MessageListClass",
    "MessageListClass::Init",
    "MessageListClass::Reset",
    "MessageListClass::Add_Message",
    "MessageListClass::Get_Message",
    "MessageListClass::Get_Label",
    "MessageListClass::Concat_Message",
    "MessageListClass::Add_Edit",
    "MessageListClass::Remove_Edit",
    "MessageListClass::Get_Edit_Buf",
    "MessageListClass::Set_Edit_Color",
    "MessageListClass::Manage",
    "MessageListClass::Input",
    "MessageListClass::Draw",
    "MessageListClass::Num_Messages",
    "MessageListClass::Set_Width",
    "MessageListClass::Trim_Message",
    "MessageListClass::Compute_Y",
    "MessageListClass::Set_Edit_Focus",
    "MessageListClass::Has_Edit_Focus",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DWIN32")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def pin_widths(text):
    text = re.sub(r"\bunsigned long\b", "uint32_t", text)
    # The 64-bit message id stays `long long`; only the Win32 32-bit `long`
    # is pinned.
    return re.sub(r"(?<!long )\blong\b(?! long)", "int32_t", text)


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
        print("prepare_msglist: %s is not a directory" % root, file=sys.stderr)
        return 1

    cpp = root / "msglist.cpp"
    text = cpp.read_text()
    text = text.replace('#include "function.h"',
                        '#include "msgliststub.h"\n#include "msglist.h"')
    text = pin_widths(text)
    cpp.write_text(text)

    header = root / "msglist.h"
    htext = header.read_text()
    guard = "#ifndef MSGLIST_H\n#define MSGLIST_H"
    if guard in htext and '#include "msgliststub.h"' not in htext:
        htext = htext.replace(guard, guard + '\n\n#include "msgliststub.h"', 1)
    # cpp2rust widens and reorders bitfields; these three flags are plain
    # 0/1 fields in the extraction.
    htext = re.sub(r"unsigned\s+(EnableOverflow|IsEdit|AdjustEdit)\s*:\s*1;",
                   r"uint32_t \1;", htext)
    htext = pin_widths(htext)
    header.write_text(htext)

    for name in ("msglist.cpp", "msglist.h", "msgliststub.h", "msgliststub.cpp"):
        body = strip_comments((root / name).read_text())
        for bad in ("function.h", "gadget.h", "txtlabel.h", "link.h",
                    "jshell.h", "externs.h"):
            if re.search(r'#include\s+"%s"' % re.escape(bad), body):
                raise SystemExit("prepare_msglist: %s still includes %s"
                                 % (name, bad))
        if name in ("msglist.cpp", "msglist.h") and re.search(
                r"\bunsigned long\b", body):
            raise SystemExit("prepare_msglist: %s still has an unpinned "
                             "`unsigned long`" % name)
        if name in ("msglist.cpp", "msglist.h") and re.search(
                r"(?<!long )\blong\b(?! long)", body):
            raise SystemExit("prepare_msglist: %s still has an unpinned `long`"
                             % name)

    for member in MEMBERS:
        if member not in cpp.read_text():
            raise SystemExit("prepare_msglist: %s did not survive" % member)

    for marker in ("class MessageListClass", "TextLabelClass * MessageList;",
                   "int MessageX;", "int MessageY;", "int MaxMessages;",
                   "int MaxChars;", "int Height;", "TextLabelClass *EditLabel;",
                   "char EditBuf[MAX_MESSAGE_LENGTH + 30];",
                   "char OverflowBuf[MAX_MESSAGE_LENGTH + 30];",
                   "int EditCurPos;", "int EditInitPos;", "char CursorChar;",
                   "int OverflowStart;", "int OverflowEnd;", "int Width;",
                   "char MessageBuffers[MAX_NUM_MESSAGES][MAX_MESSAGE_LENGTH + 30];",
                   "char BufferAvail[MAX_NUM_MESSAGES];",
                   "#define\tMAX_MESSAGE_LENGTH\t\t120",
                   "#define\tMAX_NUM_MESSAGES\t\t\t14",
                   "uint32_t EnableOverflow;", "uint32_t IsEdit;",
                   "uint32_t AdjustEdit;"):
        if marker not in header.read_text():
            raise SystemExit("prepare_msglist: %r is missing from the header"
                             % marker)

    errors = compile_errors(root)
    if errors:
        raise SystemExit("prepare_msglist: the extraction still has %d compile "
                         "errors" % errors)
    write_hierarchy(root)
    print("prepare_msglist: umbrella routed at the stub, widths pinned, "
          "bitfields flattened, 0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
