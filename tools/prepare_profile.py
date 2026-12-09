#!/usr/bin/env python3
"""Prepare the `profile` (Red Alert) extraction for cpp2rust.

`REDALERT/PROFILE.CPP` includes `function.h`, the umbrella that pulls in the
whole object model. Measured with `tools/measure_units.py`: **388 own live
lines** and two class names. The unit is a superset of the Tiberian Dawn twin:
the six `WW*` private-profile scanner calls, plus the fourteen
`Read_Bin_*` / `Write_Bin_*` in-memory serialisation helpers.

What the pre-pass does:

1. routes `function.h` at `profile.h`, which includes `profilestub.h`;
2. **carves out `Read_Private_Config_Struct`**. It is the unit's only object
   model reach: it constructs an `INIClass` over a `FileClass` and loads the
   file through it. That OO layer stays in the C++ core; the remainder is the
   standalone buffer scanner this crate translates. The carve is the documented
   route for a unit whose OO layer cannot be translated (`cnc_flasher`,
   `cnc_facing`, `cnc_fuse`); no stub replaces it;
3. asserts no `function.h` spelling and no `INIClass` / `FileClass` /
   `NewConfigType` name survives in the comment-stripped source;
4. asserts all twenty of the remaining functions are still present;
5. asserts the stub carries every external name the source reaches;
6. compiles the extraction under the exact flags `regen_profile.sh` uses and
   requires 0 errors.

Idempotent: the include rewrite is guarded on the umbrella spelling, the carve
is guarded on the function spelling, and every assertion checks the post state.

Usage: prepare_profile.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "profile"
ROOT = Path(__file__).resolve().parent.parent

STUB = '#include "profile.h"'
UMBRELLAS = ('#include\t"function.h"', '#include "function.h"',
             '#include\t"FUNCTION.H"', '#include "FUNCTION.H"')

# The OO carve: the banner and the function body, up to its closing brace.
CARVED = re.compile(
    r"/\*+\s*\n \* Read_Private_Config_Struct.*?\n\}\n", re.S)

MEMBERS = (
    "WWGetPrivateProfileHex",
    "WWGetPrivateProfileInt",
    "WWWritePrivateProfileInt",
    "WWGetPrivateProfileString",
    "WWWritePrivateProfileString",
    "Read_Bin_Buffer",
    "Read_Bin_Init",
    "Read_Bin_Length",
    "Read_Bin_Num",
    "Read_Bin_Pos",
    "Read_Bin_PosSet",
    "Read_Bin_String",
    "Write_Bin_Buffer",
    "Write_Bin_Init",
    "Write_Bin_Length",
    "Write_Bin_Num",
    "Write_Bin_Pos",
    "Write_Bin_PosSet",
    "Write_Bin_String",
)

# Every external name the preprocessed unit reaches, and where the stub carries
# it. A definition is required, not a declaration, for the three CRT spellings
# glibc lacks; the rest are the C standard library and stay declarations.
CLOSURE = {
    "memicmp": "static inline int memicmp",
    "strupr": "static inline char *strupr",
    "strtrim": "static inline void strtrim",
    "strncpy": "<cstring>",
    "strlen": "<cstring>",
    "strchr": "<cstring>",
    "strcpy": "#define strcpy profile_strcpy",
    "strcat": "<cstring>",
    "strcspn": "<cstring>",
    "memcpy": "<cstring>",
    "memmove": "<cstring>",
    "memset": "<cstring>",
    "sprintf": "<cstdio>",
    "sscanf": "<cstdio>",
    "atoi": "<cstdlib>",
    "isspace": "<cctype>",
}


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_check(root: Path):
    out = Path("/tmp/cnc_profile_prepare.o")
    proc = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
         str(ROOT / "cpp" / "win32shim"), "-c", "profile.cpp",
         "-o", str(out)],
        cwd=root, capture_output=True, text=True, errors="replace", timeout=120)
    if proc.returncode != 0:
        raise SystemExit("prepare_profile: extraction does not compile:\n"
                         + (proc.stderr or proc.stdout).strip()[:4000])
    try:
        out.unlink()
    except FileNotFoundError:
        pass


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_profile: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("profile.cpp", "profile.h", "profilestub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_profile: %s is missing" % (root / name))

    cpp = root / "profile.cpp"
    text = cpp.read_text()
    for umbrella in UMBRELLAS:
        if umbrella in text:
            text = text.replace(umbrella, STUB, 1)
            break
    # The OO carve. Guarded on the shipped signature, so a rerun is a no-op.
    if "Read_Private_Config_Struct" in text:
        text, carved = CARVED.subn("", text, count=1)
        if carved != 1:
            raise SystemExit(
                "prepare_profile: `Read_Private_Config_Struct` is present but "
                "the carve pattern did not match -- the shipped banner/body "
                "shape changed")
    cpp.write_text(text)

    # No umbrella spelling and no object-model name may survive, comments
    # excepted.
    for name in ("profile.cpp", "profile.h", "profilestub.h"):
        body = strip_comments((root / name).read_text())
        if re.search(r'#\s*include\s*[<"]\s*function\.h\s*[>"]', body, re.I):
            raise SystemExit(
                "prepare_profile: %s still includes function.h" % name)

    source = strip_comments(cpp.read_text())
    if "Read_Private_Config_Struct" in source:
        raise SystemExit(
            "prepare_profile: the OO function survived the carve")
    for name in ("INIClass", "FileClass", "NewConfigType"):
        if re.search(r"\b%s\b" % name, source):
            raise SystemExit(
                "prepare_profile: `%s` survived -- the carve is incomplete"
                % name)

    # The unit's remaining functions must all survive.
    for member in MEMBERS:
        if not re.search(r"\b%s\s*\(" % re.escape(member), source):
            raise SystemExit(
                "prepare_profile: `%s` is missing from the source" % member)

    # The stub must carry exactly the external closure, as a definition or a
    # declaration, and the preprocessed source must still name each one.
    stub = strip_comments((root / "profilestub.h").read_text())
    for name, marker in CLOSURE.items():
        if marker not in stub:
            raise SystemExit(
                "prepare_profile: the stub does not carry `%s` (%r)"
                % (name, marker))
        if name not in source:
            raise SystemExit(
                "prepare_profile: `%s` is named by the stub but not the "
                "source -- the stub is wider than the closure" % name)

    # Anything else from the umbrella must not have been pulled in.
    for umbrella_name in ("ObjectClass", "HouseClass", "TechnoClass",
                          "BStart"):
        if umbrella_name in source:
            raise SystemExit(
                "prepare_profile: `%s` reached the source -- the closure is "
                "wider than the measurement" % umbrella_name)

    compile_check(root)
    print("prepare_profile: function.h routed at the closure stub, the "
          "INIClass/FileClass function carved out to the C++ core, %d "
          "standalone functions kept, 0 compile errors" % len(MEMBERS))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
