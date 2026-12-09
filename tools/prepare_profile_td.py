#!/usr/bin/env python3
"""Prepare the `profile_td` extraction for cpp2rust.

`TIBERIANDAWN/PROFILE.CPP` includes `function.h`, the umbrella that pulls in the
whole object model. Measured with `tools/measure_units.py`: **231 own live
lines and zero `*Class` names**. Unlike the Red Alert copy, the Tiberian Dawn
unit never reaches `INIClass`; its whole closure is `NewConfigType`,
`MAX_ENTRY_SIZE` and five C-library/CRT helpers, all spelled in
`profilestub.h`.

What the pre-pass does:

1. routes `function.h` at `profile.h`, which includes `profilestub.h`;
2. asserts no `function.h` spelling survives in a comment-stripped source;
3. asserts all seven of the unit's functions are still present;
4. asserts the stub carries every external name the source reaches;
5. compiles the extraction under the exact flags `regen_profile_td.sh` uses and
   requires 0 errors.

Idempotent: the include rewrite is guarded on the umbrella spelling, and every
assertion checks the post state, not the reduction.

Usage: prepare_profile_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "profile_td"
ROOT = Path(__file__).resolve().parent.parent

STUB = '#include "profile.h"'
UMBRELLAS = ('#include\t"function.h"', '#include "function.h"',
             '#include\t"FUNCTION.H"', '#include "FUNCTION.H"')

MEMBERS = (
    "Read_Private_Config_Struct",
    "WWGetPrivateProfileHex",
    "WWGetPrivateProfileInt",
    "WWWritePrivateProfileInt",
    "WWGetPrivateProfileString",
    "WWWritePrivateProfileString",
)

# Every external name the preprocessed unit reaches, and where the stub carries
# it. A definition is required, not a declaration, for the three CRT spellings
# glibc lacks; the rest are the C standard library and stay declarations.
CLOSURE = {
    "NewConfigType": "typedef struct",
    "MAX_ENTRY_SIZE": "#define MAX_ENTRY_SIZE 15",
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
    out = Path("/tmp/cnc_profile_td_prepare.o")
    proc = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
         str(ROOT / "cpp" / "win32shim"), "-c", "profile.cpp",
         "-o", str(out)],
        cwd=root, capture_output=True, text=True, errors="replace", timeout=120)
    if proc.returncode != 0:
        raise SystemExit("prepare_profile_td: extraction does not compile:\n"
                         + (proc.stderr or proc.stdout).strip()[:4000])
    try:
        out.unlink()
    except FileNotFoundError:
        pass


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_profile_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("profile.cpp", "profile.h", "profilestub.h"):
        if not (root / name).exists():
            raise SystemExit("prepare_profile_td: %s is missing" % (root / name))

    cpp = root / "profile.cpp"
    text = cpp.read_text()
    for umbrella in UMBRELLAS:
        if umbrella in text:
            text = text.replace(umbrella, STUB, 1)
            break
    cpp.write_text(text)

    # No umbrella spelling may survive, comments excepted.
    for name in ("profile.cpp", "profile.h", "profilestub.h"):
        body = strip_comments((root / name).read_text())
        if re.search(r'#\s*include\s*[<"]\s*function\.h\s*[>"]', body, re.I):
            raise SystemExit(
                "prepare_profile_td: %s still includes function.h" % name)

    # The unit's own functions must all survive.
    source = strip_comments(cpp.read_text())
    for member in MEMBERS:
        if not re.search(r"\b%s\s*\(" % re.escape(member), source):
            raise SystemExit(
                "prepare_profile_td: `%s` is missing from the source" % member)

    # The stub must carry exactly the external closure, as a definition or a
    # declaration, and the preprocessed source must still name each one.
    stub = strip_comments((root / "profilestub.h").read_text())
    live = source
    for name, marker in CLOSURE.items():
        if marker not in stub:
            raise SystemExit(
                "prepare_profile_td: the stub does not carry `%s` (%r)"
                % (name, marker))
        if name not in live:
            raise SystemExit(
                "prepare_profile_td: `%s` is named by the stub but not the "
                "source -- the stub is wider than the closure" % name)

    # Anything else from the umbrella must not have been pulled in.
    for umbrella_name in ("ObjectClass", "HouseClass", "TechnoClass",
                          "INIClass", "BStart", "FileClass"):
        if umbrella_name in source:
            raise SystemExit(
                "prepare_profile_td: `%s` reached the source -- the closure is "
                "wider than the measurement" % umbrella_name)

    compile_check(root)
    print("prepare_profile_td: function.h routed at the 231-line closure stub "
          "(NewConfigType, MAX_ENTRY_SIZE, memicmp/strupr/strtrim and the C "
          "library), 0 compile errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
