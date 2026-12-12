#!/usr/bin/env bash
# Re-translate cpp/extracted/dllinterfaceeditor (REDALERT/DLLInterfaceEditor.cpp,
# live: 511 own live lines under the shipped defines).
#
# Closure: `dllinterfaceeditorstub.cpp` (flattened Map/Scen/Cell/Template/
# CCFile/CCINI/MFCD/GraphicBuffer/GraphicViewPort/Palette recorders over
# scripted state, the malloc-backed SAFEARRAY surface, DLL_Startup) and
# `dllinterfaceeditor.cpp` (the shipped bodies), in that order so the
# post-step's numeric suffixes are stable.
#
# `tools/prepare_dllinterfaceeditor.py` runs first and asserts the extraction
# is still prepared: the umbrellas routed, the extraction verbatim apart
# from routing, every live function present, and 0 compile errors in both
# TUs under the shipped defines.
#
# `tools/patch_dllinterfaceeditor_output.py` is the post-step: shipped-value
# pins, the pointer sprintf CrtArg::Str routing, and the snprintf/fprintf
# reroutes onto the crate helpers.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_dllinterfaceeditor.py" cpp/extracted/dllinterfaceeditor
find "$root/cpp/extracted/dllinterfaceeditor" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/dllinterfaceeditor
python3 - <<'PY'
import json, os
def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]
files = ["dllinterfaceeditorstub.cpp", "dllinterfaceeditor.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f dllinterfaceeditor.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o dllinterfaceeditor.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/dllinterfaceeditor/dllinterfaceeditor.raw.rs ${TMPDIR:-/tmp}/cnc_dllinterfaceeditor.1.rs
python3 tools/patch_dllinterfaceeditor_output.py ${TMPDIR:-/tmp}/cnc_dllinterfaceeditor.1.rs ${TMPDIR:-/tmp}/cnc_dllinterfaceeditor.2.rs
mkdir -p rust/cnc_dllinterfaceeditor/generated
cp ${TMPDIR:-/tmp}/cnc_dllinterfaceeditor.2.rs rust/cnc_dllinterfaceeditor/src/generated.rs
cp cpp/extracted/dllinterfaceeditor/dllinterfaceeditor.raw.rs rust/cnc_dllinterfaceeditor/generated/dllinterfaceeditor.raw.rs
rm -f cpp/extracted/dllinterfaceeditor/compile_commands.json cpp/extracted/dllinterfaceeditor/dllinterfaceeditor.raw.rs cpp/extracted/dllinterfaceeditor/dllinterfaceeditorstub.o cpp/extracted/dllinterfaceeditor/dllinterfaceeditor.o
echo "done"
