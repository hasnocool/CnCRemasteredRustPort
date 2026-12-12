#!/usr/bin/env bash
# Re-translate cpp/extracted/dllinterfaceeditor_td
# (TIBERIANDAWN/DLLInterfaceEditor.cpp, live: 497 own live lines under the
# shipped defines).
#
# Closure: `dllinterfaceeditorstub_td.cpp` (flattened Map/Cell/Template/
# CCFile/MixFile/GraphicBuffer/GraphicViewPort recorders over scripted
# state, the flat GamePalette seam, the placement-new palette allocation,
# the malloc-backed SAFEARRAY surface) and `dllinterfaceeditor_td.cpp`
# (the shipped bodies), in that order so the post-step's numeric suffixes
# are stable.
#
# `tools/prepare_dllinterfaceeditor_td.py` runs first and asserts the
# extraction is still prepared: the umbrellas routed, the extraction
# verbatim apart from routing, every live function present, and 0 compile
# errors in both TUs under the shipped defines.
#
# `tools/patch_dllinterfaceeditor_td_output.py` is the post-step:
# shipped-value pins, the pointer sprintf CrtArg::Str routing, and the
# snprintf/fprintf reroutes onto the crate helpers.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_dllinterfaceeditor_td.py" cpp/extracted/dllinterfaceeditor_td
find "$root/cpp/extracted/dllinterfaceeditor_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/dllinterfaceeditor_td
python3 - <<'PY'
import json, os
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["dllinterfaceeditorstub_td.cpp", "dllinterfaceeditor_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f dllinterfaceeditor_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dllinterfaceeditor_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditor_td.raw.rs ${TMPDIR:-/tmp}/cnc_dllinterfaceeditor_td.1.rs
python3 tools/patch_dllinterfaceeditor_td_output.py ${TMPDIR:-/tmp}/cnc_dllinterfaceeditor_td.1.rs ${TMPDIR:-/tmp}/cnc_dllinterfaceeditor_td.2.rs
mkdir -p rust/cnc_dllinterfaceeditor_td/generated
cp ${TMPDIR:-/tmp}/cnc_dllinterfaceeditor_td.2.rs rust/cnc_dllinterfaceeditor_td/src/generated.rs
cp cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditor_td.raw.rs rust/cnc_dllinterfaceeditor_td/generated/dllinterfaceeditor_td.raw.rs
rm -f cpp/extracted/dllinterfaceeditor_td/compile_commands.json cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditor_td.raw.rs cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditorstub_td.o cpp/extracted/dllinterfaceeditor_td/dllinterfaceeditor_td.o
echo "done"
