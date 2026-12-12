#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
export PATH="$HOME/.cargo/bin:$PATH"
cpp2rust="${CPP2RUST:-$root/tools/run_cpp2rust.sh}"
[[ -x "$cpp2rust" ]] || { echo "cpp2rust not found (set CPP2RUST=...)" >&2; exit 1; }
python3 "$root/tools/prepare_mapedsel_td.py" cpp/extracted/mapedsel_td
find "$root/cpp/extracted/mapedsel_td" \( -name '*.cpp' -o -name '*.h' -o -name '*.hpp' \) -print0 | xargs -0 -r python3 "$root/tools/cnc_long.py"
cd cpp/extracted/mapedsel_td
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
files = ["mapedseltdstub.cpp", "mapedsel_td.cpp"]
json.dump(
    [{"directory": os.getcwd(), "file": os.path.join(os.getcwd(), f), "arguments": args(f)} for f in files],
    open("compile_commands.json", "w"), indent=1,
)
PYEOF
rm -f mapedsel_td.raw.rs
"$cpp2rust" --model=unsafe --dir=. -o mapedsel_td.raw.rs
cd "$root"
python3 tools/normalize_cpp2rust.py cpp/extracted/mapedsel_td/mapedsel_td.raw.rs /tmp/cnc_mapedsel_td.1.rs
python3 tools/patch_mapedsel_td_output.py /tmp/cnc_mapedsel_td.1.rs /tmp/cnc_mapedsel_td.2.rs
mkdir -p rust/cnc_mapedsel_td/src rust/cnc_mapedsel_td/generated
cp /tmp/cnc_mapedsel_td.2.rs rust/cnc_mapedsel_td/src/generated.rs
cp cpp/extracted/mapedsel_td/mapedsel_td.raw.rs rust/cnc_mapedsel_td/generated/mapedsel_td.raw.rs
rm -f cpp/extracted/mapedsel_td/compile_commands.json cpp/extracted/mapedsel_td/mapedsel_td.raw.rs cpp/extracted/mapedsel_td/mapedseltdstub.cpp.o cpp/extracted/mapedsel_td/mapedsel_td.cpp.o
echo "done"
