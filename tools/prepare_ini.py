#!/usr/bin/env python3
"""Trim the `ini` closure to its Straw/Pipe half.

`INIClass` speaks two dialects of the same protocol: it can load from and save
to a `FileClass` (the game's file layer, which drags in the whole `wwfile.h`
DirectDraw-backed closure), or from any `Straw` / to any `Pipe`. The file
overloads are thin adapters that build a `FileStraw(file)` / `FilePipe(file)`
temporary and hand it to the stream version as a non-const reference -- an
MSVC-ism that modern clang rejects, and the reason this module sat unmigrated.

Every consumer that matters uses the stream form (the INI bytes arrive through
a straw in every call site in the game), so the pre-pass drops the file
overloads and the `wwfile.h` include instead of porting the file layer: the
same trim that `xstraw`/`xpipe` already apply to the lzw closures, for the same
reason. Nothing reachable from `Load(Straw &)` / `Save(Pipe &)` is lost.

Idempotent: it rewrites the checked-in extraction in place and asserts that no
`FileClass`, `FileStraw`, `FilePipe` or `wwfile.h` spelling survives.

Usage: prepare_ini.py [DIR]
"""
import json
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ini"

REMOVALS = {
    "ini.h": [
        '#include\t"wwfile.h"\n',
        "\t\tbool Load(FileClass & file);\n",
        "\t\tint Save(FileClass & file) const;\n",
    ],
    "readline.h": [
        '#include\t"wwfile.h"\n',
        "int Read_Line(FileClass & file, char * buffer, int len, bool & eof);\n",
    ],
}

FUNCTION_REMOVALS = {
    "ini.cpp": [
        ("bool INIClass::Load(FileClass & file)\n"
         "{\n"
         "\treturn(Load(FileStraw(file)));\n"
         "}\n", "the Load(FileClass&) adapter"),
        ("int INIClass::Save(FileClass & file) const\n"
         "{\n"
         "\treturn(Save(FilePipe(file)));\n"
         "}\n", "the Save(FileClass&) adapter"),
    ],
    "readline.cpp": [
        ('#include\t"wwfile.h"\n', "the wwfile.h include"),
        ("int Read_Line(FileClass & file, char * buffer, int len, bool & eof)\n"
         "{\n"
         "\treturn(Read_Line(FileStraw(file), buffer, len, eof));\n"
         "}\n", "the Read_Line(FileClass&) adapter"),
    ],
}

# `readline.cpp` pulls the whole object model in through `function.h` for one
# helper (`Read_Line` uses it for a `BOOL` typedef that `<windows.h>`, already
# included by the ini headers, provides). The umbrella include is the blocker
# this whole migration exists to avoid, and nothing in the file needs it.
UMBRELLA_REMOVALS = {
    "readline.cpp": [('#include "function.h"\n', "the function.h umbrella include")],
}

FORBIDDEN = ("FileClass", "FileStraw", "FilePipe", "wwfile.h", 'function.h"')

# Explicit hoist-only pairs (no scan_hierarchy), verbatim from
# patch_ini_output.py LIST_HIERARCHY + NODE_FIELD_OWNERS: List/Node
# instantiations take GenericList/GenericNode fields, and the INI entry
# types (Node instantiations) take GenericNode's two pointers.
HOIST_ONLY_PAIRS = [
    ("List_INIClass_INIEntry_", "GenericList"),
    ("List_INIClass_INISection_", "GenericList"),
    ("Node_INIClass_INIEntry_", "GenericNode"),
    ("Node_INIClass_INISection_", "GenericNode"),
    ("INIClass_INIEntry", "GenericNode"),
    ("INIClass_INISection", "GenericNode"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json explicitly for normalize --hierarchy."""
    manifest = {"pairs": [
        {"derived": d, "base": b, "kind": "hoist_only"}
        for d, b in HOIST_ONLY_PAIRS]}
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_ini: {root} is not a directory", file=sys.stderr)
        return 1

    # Each removal is idempotent: an already-trimmed extraction is fine, and a
    # block that *should* still be there but is not is a failure only if the
    # forbidden spellings survive below.
    for name, blocks in REMOVALS.items():
        path = root / name
        text = path.read_text()
        for block in blocks:
            text = text.replace(block, "")
        path.write_text(text)

    for name, blocks in UMBRELLA_REMOVALS.items():
        path = root / name
        text = path.read_text()
        for block, what in blocks:
            text = text.replace(block, "")
        path.write_text(text)

    for name, blocks in FUNCTION_REMOVALS.items():
        path = root / name
        text = path.read_text()
        for block, what in blocks:
            text = text.replace(block, "")
        path.write_text(text)

    for name in ("ini.h", "ini.cpp", "readline.h", "readline.cpp"):
        text = (root / name).read_text()
        for bad in FORBIDDEN:
            if bad in text:
                print(f"prepare_ini: {name} still mentions '{bad}'",
                      file=sys.stderr)
                return 1
    # `function.h` must be gone from every file in the closure, or the whole
    # object model comes with it.
    for name in ("ini.h", "ini.cpp", "readline.h", "readline.cpp"):
        if 'function.h"' in (root / name).read_text():
            print(f"prepare_ini: {name} still includes function.h", file=sys.stderr)
            return 1
    # The stream half must survive, or the trim was too greedy.
    for name, needed in (("ini.h", "bool Load(Straw & file);"),
                         ("ini.h", "int Save(Pipe & file) const;"),
                         ("readline.h", "int Read_Line(Straw & file")):
        if needed not in (root / name).read_text():
            print(f"prepare_ini: {name} lost its stream half", file=sys.stderr)
            return 1
    write_hierarchy(root)
    print("prepare_ini: trimmed to the Straw/Pipe half "
          "(FileClass overloads and wwfile.h removed)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())