#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mapedplc_td.py" cpp/extracted/mapedplc_td
find "$root/cpp/extracted/mapedplc_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/mapedplc_td
python3 - <<'PYEOF'
import json, os
def args(file):
    # Absolute input paths (cpp2rust resolves relative ones
    # against its own working directory, not compile_commands').
    ap = os.path.join(os.getcwd(), file)
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS",
        "-I.", "-isystem", os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", ap, "-o", ap + ".o",
    ]
files = ["mapedplctdstub.cpp", "mapedplc_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mapedplc_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapedplc_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapedplc_td/mapedplc_td.raw.rs /tmp/cnc_mapedplc_td.1.rs
python3 tools/patch_mapedplc_td_output.py /tmp/cnc_mapedplc_td.1.rs /tmp/cnc_mapedplc_td.2.rs
mkdir -p rust/cnc_mapedplc_td/src rust/cnc_mapedplc_td/generated
cp /tmp/cnc_mapedplc_td.2.rs rust/cnc_mapedplc_td/src/generated.rs
cp cpp/extracted/mapedplc_td/mapedplc_td.raw.rs rust/cnc_mapedplc_td/generated/mapedplc_td.raw.rs
rm -f cpp/extracted/mapedplc_td/compile_commands.json cpp/extracted/mapedplc_td/mapedplc_td.raw.rs cpp/extracted/mapedplc_td/mapedplctdstub.cpp.o cpp/extracted/mapedplc_td/mapedplc_td.cpp.o
echo "done"
