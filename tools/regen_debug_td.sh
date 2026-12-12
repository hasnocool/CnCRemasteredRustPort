#!/usr/bin/env bash
# Re-translate cpp/extracted/debug_td (`Debug_Key`/`Self_Regulate` from
# TIBERIANDAWN/DEBUG.CPP). Closure: debugtdstub.cpp (the recorder globals'
# storage, first) plus debug.cpp, over debugtdstub.h. The TU order pins the
# cpp2rust numeric suffixes the patch asserts (Debug_Key_65,
# Self_Regulate_70).
#
# `tools/prepare_debug_td.py` runs first and asserts the extraction is still
# prepared: function.h routed at the stub, CHEAT_KEYS defined the way
# DEFINES.H:88 defines it, both functions present in the preprocessed
# output, and the NEVER/#if(0)-only names absent from it.
#
# `tools/patch_debug_td_output.py` is the second post-step, and it asserts
# the shipped key codes and enum values the switch dispatches on.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"

cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }

python3 "$root/tools/prepare_debug_td.py" cpp/extracted/debug_td
find "$root/cpp/extracted/debug_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"

cd cpp/extracted/debug_td
python3 - <<'PY'
import json, os

def args(file):
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
        os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", file, "-o", file + ".o",
    ]

files = ["debugtdstub.cpp", "debug.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": f, "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PY
rm -f debug_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o debug_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/debug_td/debug_td.raw.rs /tmp/cnc_debug_td.1.rs
python3 tools/patch_debug_td_output.py /tmp/cnc_debug_td.1.rs /tmp/cnc_debug_td.2.rs
mkdir -p rust/cnc_debug_td/generated
cp /tmp/cnc_debug_td.2.rs rust/cnc_debug_td/src/generated.rs
cp cpp/extracted/debug_td/debug_td.raw.rs rust/cnc_debug_td/generated/debug_td.raw.rs
rm -f cpp/extracted/debug_td/compile_commands.json cpp/extracted/debug_td/debug_td.raw.rs \
      cpp/extracted/debug_td/debugtdstub.cpp.o cpp/extracted/debug_td/debug.cpp.o
echo "done"
