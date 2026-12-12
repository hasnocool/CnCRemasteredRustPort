#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mapedtm_td.py" cpp/extracted/mapedtm_td
find "$root/cpp/extracted/mapedtm_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/mapedtm_td
python3 - <<'PYEOF'
import json, os
def args(file):
    ap = os.path.join(os.getcwd(), file)
    return [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
        "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS",
        "-I.", "-isystem", os.path.join(os.getcwd(), "..", "..", "win32shim"),
        "-c", ap, "-o", ap + ".o",
    ]
files = ["mapedtmtdstub.cpp", "mapedtm_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mapedtm_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapedtm_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapedtm_td/mapedtm_td.raw.rs /tmp/cnc_mapedtm_td.1.rs --hierarchy cpp/extracted/mapedtm_td/hierarchy.json
python3 tools/patch_mapedtm_td_output.py /tmp/cnc_mapedtm_td.1.rs /tmp/cnc_mapedtm_td.2.rs
mkdir -p rust/cnc_mapedtm_td/src rust/cnc_mapedtm_td/generated
cp /tmp/cnc_mapedtm_td.2.rs rust/cnc_mapedtm_td/src/generated.rs
cp cpp/extracted/mapedtm_td/mapedtm_td.raw.rs rust/cnc_mapedtm_td/generated/mapedtm_td.raw.rs
rm -f cpp/extracted/mapedtm_td/compile_commands.json cpp/extracted/mapedtm_td/mapedtm_td.raw.rs cpp/extracted/mapedtm_td/mapedtmtdstub.cpp.o cpp/extracted/mapedtm_td/mapedtm_td.cpp.o
echo "done"
