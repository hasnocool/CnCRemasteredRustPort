#!/usr/bin/env bash
# Re-translate cpp/extracted/menus (`MENUS.CPP`, the Red Alert menu system).
#
# Closure: `menus.cpp`, and `menusstub.h`/`menusstub.cpp` -- the de-virtualised
# gadget hierarchy with the shipped constructors, the menu tables, the window
# layer, the text printers, the scripted keyboard/gadget input and the
# option/theme/palette/random/CD/expansion/DDE globals. The stub TU is
# translated alongside the module, exactly as `gscreen` and `edit` translate
# their recorder TUs, so the Rust record and the C++ record are the same code.
#
# The extraction compiles under the shipped Red Alert `WIN32` defines, which
# is what makes the `KEY.H` values (and `Check_Menu`'s keyboard mask) the live
# ones; `tools/prepare_menus.py` asserts the prepared state and 0 errors.
#
# `tools/patch_menus_output.py` is the post-step: it hoists the four-deep
# gadget bases to the derived offset zero, restores the base-constructor
# calls, casts every inherited-method receiver, and rewrites the one
# fallthrough switch (`KN_LMOUSE` -> `KN_RETURN`) that cpp2rust lowers through
# its unavailable `switch!` macro.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_menus.py" cpp/extracted/menus
find "$root/cpp/extracted/menus" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/menus
python3 - "$root" <<'PY'
import json, os, sys

root = sys.argv[1]

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS", "-I.",
        "-isystem", os.path.join(root, "cpp", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["menus.cpp", "menusstub.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f menus.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o menus.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/menus/menus.raw.rs /tmp/cnc_menus.1.rs --hierarchy cpp/extracted/menus/hierarchy.json
python3 tools/patch_menus_output.py /tmp/cnc_menus.1.rs /tmp/cnc_menus.2.rs
cp /tmp/cnc_menus.2.rs rust/cnc_menus/src/generated.rs
cp cpp/extracted/menus/menus.raw.rs rust/cnc_menus/generated/menus.raw.rs
rm -f cpp/extracted/menus/compile_commands.json \
      cpp/extracted/menus/menus.raw.rs \
      cpp/extracted/menus/menus.cpp.o cpp/extracted/menus/menusstub.cpp.o
echo "done"
